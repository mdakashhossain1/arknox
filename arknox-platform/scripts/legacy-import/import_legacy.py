"""Moves the data of the old Arknox site (a MariaDB dump) into the new PostgreSQL schema.

    python import_legacy.py --dump <file.sql> [--apply] [--remove-qa] [--allow-remote]

The database comes from the environment variable named by --db-env (default DATABASE_URL).
Without --apply the whole import runs in one transaction and is rolled back. Only a local
host is accepted unless --allow-remote is given. Output holds counts and sums only.
See docs/specs/legacy-import.md.
"""

import argparse
import collections
import json
import os
import re
import subprocess
import sys
import tempfile
import uuid
from datetime import datetime
from decimal import ROUND_HALF_UP, Decimal
from html.parser import HTMLParser
from urllib.parse import unquote, urlparse

from dump_reader import read_dump

D0 = Decimal(0)
SYSTEM_PID = "00000000-0000-0000-0000-00000000a001"
ACTOR = "Legacy import"
NO_PASSWORD = "!legacy-import-no-password"
QA_EMAILS = ("qa+alpha@example.org", "qa+bravo@example.org")
OFFSET = {"ist": "+05:30", "utc": "+00:00"}
TAX_BP = 1800
INSTALMENT_KEY = "payment_periods"
PAYMENT_KEY = "payment_periods/paid"


def q(value):
    if value is None:
        return "NULL"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, Decimal)):
        return str(value)
    return "'" + str(value).replace("\0", "").replace("'", "''") + "'"


def ts(value, zone):
    if value is None or str(value).startswith("0000"):
        return "now()"
    return q(str(value).replace(" ", "T") + OFFSET[zone]) + "::timestamptz"


def minor(value):
    return int((Decimal(value) * 100).quantize(Decimal(1), rounding=ROUND_HALF_UP))


def line(value, limit, floor=1):
    text = re.sub(r"\s+", " ", (value or "").strip())
    return text[:limit].strip() if len(text) >= floor else None


class Cleaner(HTMLParser):
    KEEP = {"p", "br", "h2", "h3", "strong", "em", "u", "ul", "ol", "li", "blockquote", "a"}
    RENAME = {"b": "strong", "i": "em", "h1": "h2", "h4": "h3", "h5": "h3", "h6": "h3"}
    SKIP = {"script", "style", "iframe", "object", "embed", "noscript"}

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out, self.skip, self.open = [], 0, []

    def handle_starttag(self, tag, attrs):
        tag = self.RENAME.get(tag, tag)
        if tag in self.SKIP:
            self.skip += 1
        elif not self.skip and tag in self.KEEP:
            href = dict(attrs).get("href") or ""
            if tag == "a":
                if not re.match(r"(https?://|mailto:)", href):
                    return
                self.out.append('<a href="%s">' % href.replace('"', "%22"))
            elif tag == "br":
                self.out.append("<br>")
                return
            else:
                self.out.append("<%s>" % tag)
            self.open.append(tag)

    def handle_endtag(self, tag):
        tag = self.RENAME.get(tag, tag)
        if tag in self.SKIP:
            self.skip = max(0, self.skip - 1)
        elif not self.skip and tag in self.open:
            while self.open:
                top = self.open.pop()
                self.out.append("</%s>" % top)
                if top == tag:
                    break

    def handle_data(self, data):
        if not self.skip:
            self.out.append(data.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"))


def rich(html):
    cleaner = Cleaner()
    cleaner.feed(html or "")
    cleaner.out.extend("</%s>" % tag for tag in reversed(cleaner.open))
    return "".join(cleaner.out).strip()


def slugify(text, limit=80):
    return re.sub(r"[^a-z0-9]+", "-", (text or "").lower()).strip("-")[:limit].strip("-")


def trim_words(text, limit):
    text = re.sub(r"\s+", " ", text or "").strip()
    if len(text) <= limit:
        return text
    return text[: limit - 1].rsplit(" ", 1)[0].rstrip(",.;: ") + "\u2026"


def jload(text):
    try:
        value = json.loads(text)
    except (TypeError, ValueError):
        return {}
    return value if isinstance(value, dict) else {}


class Plan:
    """Everything to write, as SQL, plus the expected figures the result is checked against."""

    def __init__(self, tables, mapped, emails):
        self.t, self.mapped, self.emails = tables, mapped, emails
        self.sql, self.expect, self.notes = [], [], collections.Counter()
        self.pid = {}

    def new_pid(self, source, source_id):
        key = (source, int(source_id))
        if key in self.mapped:
            return self.mapped[key], False
        self.pid[key] = str(uuid.uuid4())
        return self.pid[key], True

    def remember(self, source, source_id, target, pid):
        self.sql.append(
            "INSERT INTO legacy_import.map (source_table, source_id, target_table, target_pid) "
            "VALUES (%s, %d, %s, %s) ON CONFLICT DO NOTHING;"
            % (q(source), int(source_id), q(target), q(pid))
        )

    def check(self, item, legacy, dropped, actual_sql, why=""):
        self.expect.append((item, legacy, dropped, actual_sql, why))


def build(tables, mapped, emails):
    plan = Plan(tables, mapped, emails)
    t = tables
    users = {int(u["id"]): u for u in t["users"]}
    orders = {int(o["id"]): o for o in t["project_orders"]}
    plan_users(plan, users)
    plan_money(plan, users, orders)
    plan_content(plan)
    plan_store(plan)
    plan_dropped(plan)
    return plan


def plan_users(plan, users):
    t, seen = plan.t, set(plan.emails)
    for uid, u in sorted(users.items()):
        pid, fresh = plan.new_pid("users", uid)
        if not fresh:
            continue
        email = u["email"].strip().lower()
        if email in seen:
            raise SystemExit("an account with the same email already exists (legacy user %d)" % uid)
        seen.add(email)
        name = line("%s %s" % (u["first_name"] or "", u["last_name"] or ""), 100) or email.split("@")[0]
        digits = re.sub(r"\D", "", u["phone"] or "")
        phone = "+91" + digits if re.fullmatch(r"[6-9]\d{9}", digits) else None
        if u["phone"] and not phone:
            plan.notes["phones not imported (not a 10 digit mobile)"] += 1
        month = day = None
        if u["dob"] and re.fullmatch(r"\d{4}-\d{2}-\d{2}", u["dob"]):
            month, day = int(u["dob"][5:7]), int(u["dob"][8:10])
            if not (1 <= month <= 12 and 1 <= day <= 31) or (month == 2 and day > 29) or (month in (4, 6, 9, 11) and day > 30):
                month = day = None
        org = str(uuid.uuid4())
        created = ts(u["created_at"], "utc")
        plan.sql.append(
            "INSERT INTO users (pid, email, password, name, language, phone, phone_country, email_verified_at,"
            " birth_month, birth_day, created_at, updated_at) VALUES (%s, %s, %s, %s, 'en', %s, %s, %s, %s, %s, %s, %s);"
            % (q(pid), q(email), q(NO_PASSWORD), q(name), q(phone), q("IN" if phone else None), created,
               q(month), q(day), created, created)
        )
        plan.sql.append(
            "INSERT INTO organizations (pid, name, created_at, updated_at) VALUES (%s, %s, %s, %s);"
            % (q(org), q(name), created, created)
        )
        plan.sql.append(
            "INSERT INTO memberships (role, organization_id, user_id, created_at, updated_at) "
            "SELECT 'owner', o.id, u.id, %s, %s FROM organizations o, users u WHERE o.pid = %s AND u.pid = %s;"
            % (created, created, q(org), q(pid))
        )
        subject = (u["oauth_uid"] or u["google_id"] or "").strip()
        if re.fullmatch(r"[A-Za-z0-9_.:|-]{1,255}", subject):
            plan.sql.append(("identity", pid, subject))
            plan.notes["google identities linked"] += 1
        plan.remember("users", uid, "users", pid)
        plan.remember("users", uid, "organizations", org)
        plan.pid[("org", uid)] = org
    plan.check("users", len(users), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'users' AND target_table = 'users'")


def org_of(plan, uid):
    key = ("org", uid)
    if key in plan.pid:
        return q(plan.pid[key])
    return "(SELECT m.target_pid FROM legacy_import.map m WHERE m.source_table = 'users' AND m.source_id = %d AND m.target_table = 'organizations')" % uid


def plan_money(plan, users, orders):
    t = plan.t
    periods = {int(p["id"]): p for p in t["payment_periods"]}
    by_project = collections.defaultdict(list)
    for p in sorted(periods.values(), key=lambda r: (r["payment_date"] or "", int(r["id"]))):
        by_project[int(p["project_order_id"])].append(p)
    online = collections.defaultdict(list)
    for r in t["online_payments"]:
        online[int(r["payment_id"])].append(r)
    razor = {o["order_id"]: o for o in t["razorpay_orders"]}
    offline = collections.defaultdict(list)
    for r in t["offline_payments"]:
        offline[int(r["payment_id"])].append(r)

    def split(p):
        pid = int(p["id"])
        amount = Decimal(p["amount"])
        if p["payment_status"] != "success":
            return {"base": amount, "tax": D0, "method": None}
        rows = sorted(online.get(pid, []), key=lambda r: (r["created_at"] or "", int(r["id"])))
        for r in rows:
            d = jload(r["payment_details"])
            gb = d if "total_amount" in d else (jload(d["gst_breakdown"]) if isinstance(d.get("gst_breakdown"), str) else d.get("gst_breakdown"))
            order = razor.get(d.get("razorpay_order_id"))
            if not gb and order and order["gst_breakdown"]:
                gb = jload(order["gst_breakdown"])
            if r["payment_method"] == "Cashfree":
                method, ref = "cashfree", r["transaction_id"] or r["order_id"]
                source = "cashfree:%s" % ref
            else:
                method = "razorpay"
                ref = d.get("razorpay_payment_id") or d.get("razorpay_order_id") or r["order_id"]
                source = "razorpay:%s" % ref if d.get("razorpay_payment_id") else "legacy-razorpay-order:%s" % ref
            base, tax = (Decimal(str(gb["base_amount"])), Decimal(str(gb["tax_amount"]))) if gb else (amount, D0)
            return {"base": base, "tax": tax, "method": method, "ref": ref, "source": source, "gross": amount, "gb": bool(gb)}
        if offline.get(pid):
            o = offline[pid][0]
            return {"base": Decimal(o["amount"]), "tax": D0, "method": None, "ref": (o["uft_number"] or "").strip() or None,
                    "source": "legacy-offline:%d" % int(o["id"]), "gross": Decimal(o["amount"]), "offline": True}
        done = [o for o in razor.values() if o["payment_id"] is not None and int(o["payment_id"]) == pid and o["status"] == "completed"]
        if done:
            o = done[0]
            return {"base": amount, "tax": D0, "method": "razorpay", "ref": o["order_id"],
                    "source": "legacy-razorpay-order:%s" % o["order_id"], "gross": amount, "gb": False}
        raise SystemExit("a paid period has no payment record")

    parts = {pid: split(p) for pid, p in periods.items()}
    for project_id, rows in by_project.items():
        gross_copy = {}
        for p in rows:
            s = parts[int(p["id"])]
            if s.get("gb") is True:
                gross_copy[s["gross"]] = (s["base"], s["tax"])
        for p in rows:
            s = parts[int(p["id"])]
            if s.get("gb") is False and s["gross"] in gross_copy:
                s["base"], s["tax"] = gross_copy[s["gross"]]
                plan.notes["gateway payments split from a sibling payment's GST breakdown"] += 1

    legacy_paid = sum(Decimal(p["amount"]) for p in periods.values() if p["payment_status"] == "success")
    legacy_open = sum(Decimal(p["amount"]) for p in periods.values() if p["payment_status"] != "success")
    legacy_price = sum(Decimal(o["project_price"]) for o in orders.values())
    expected = {"price": 0, "paid": 0, "tax": 0}
    payments = []
    for order_id, o in sorted(orders.items()):
        price = minor(o["project_price"])
        rows = by_project.get(order_id, [])
        if price <= 0 or not rows:
            raise SystemExit("a project has no price or no instalments")
        pid, fresh = plan.new_pid("project_orders", order_id)
        expected["price"] += price
        scheduled = sum(minor(parts[int(p["id"])]["base"]) for p in rows)
        shave = max(0, scheduled - price)
        if shave:
            plan.notes["instalments reduced by rounding (minor units)"] += shave
        uid = int(o["user_id"])
        if fresh:
            org = org_of(plan, uid)
            created = ts(o["created_at"], "utc")
            plan.sql.append(
                "INSERT INTO billing_profiles (organization_id) SELECT o.id FROM organizations o WHERE o.pid = %s "
                "ON CONFLICT DO NOTHING;" % org
            )
            plan.sql.append(
                "INSERT INTO projects (pid, organization_id, name, description, currency, initial_amount, tax_rate_bp, status,"
                " request_key, by_pid, by_name, created_at, updated_at) "
                "SELECT %s, o.id, %s, %s, 'INR', %d, %d, %s, %s, %s, %s, %s, %s FROM organizations o WHERE o.pid = %s;"
                % (q(pid), q(line(o["project_name"], 150, 2) or "Project"), q((o["project_purpose"] or "").strip()), price,
                   TAX_BP if o["gst_applicable"] and int(o["gst_applicable"]) else 0,
                   q("completed" if o["project_status"] == "success" else "ongoing"),
                   q(str(uuid.uuid4())), q(SYSTEM_PID), q(ACTOR), created, created, org)
            )
            plan.remember("project_orders", order_id, "projects", pid)
        for p in rows:
            s = parts[int(p["id"])]
            base = minor(s["base"])
            if shave and p["payment_status"] != "success" and base > shave:
                base -= shave
                shave = 0
            ipid, ifresh = plan.new_pid(INSTALMENT_KEY, p["id"])
            if ifresh:
                title = line(p["label"], 120) or "Instalment"
                plan.sql.append(
                    "INSERT INTO instalments (pid, project_id, title, amount, due_on, created_at, updated_at) "
                    "SELECT %s, pr.id, %s, %d, %s, pr.created_at, pr.created_at FROM projects pr WHERE pr.pid = %s;"
                    % (q(ipid), q(title), base, q(p["payment_date"]), q(pid))
                )
                plan.remember(INSTALMENT_KEY, p["id"], "instalments", ipid)
            if p["payment_status"] == "success":
                tax = minor(s["tax"])
                paid_on = p["last_payment_date"] or p["payment_date"]
                method = s["method"] or {"upi": "upi", "cash": "cash", "bank_transfer": "bank_transfer"}.get(o["mode_of_payment"], "other")
                expected["paid"] += base + tax
                expected["tax"] += tax
                payments.append((paid_on, int(p["id"]), p, s, base, tax, method, pid, ipid))

    for paid_on, period_id, p, s, base, tax, method, project_pid, ipid in sorted(payments, key=lambda r: (r[0], r[1])):
        pay_pid, fresh = plan.new_pid(PAYMENT_KEY, period_id)
        if not fresh:
            continue
        ref = line(s.get("ref"), 100)
        source = s.get("source")
        created = ts(paid_on + " 00:00:00", "ist")
        plan.sql.append(
            "INSERT INTO project_payments (pid, project_id, currency, amount, tax, tax_rate_bp, method, reference, paid_on,"
            " by_name, source_key, created_at) SELECT %s, pr.id, 'INR', %d, %d, %d, %s, %s, %s, %s, %s, %s FROM projects pr WHERE pr.pid = %s;"
            % (q(pay_pid), base, tax, TAX_BP if tax else 0, q(method), q(ref), q(paid_on), q(ACTOR), q(source), created, q(project_pid))
        )
        plan.sql.append(
            "INSERT INTO payment_allocations (payment_id, instalment_id, project_id, amount, tax) "
            "SELECT pa.id, i.id, pa.project_id, %d, %d FROM project_payments pa, instalments i WHERE pa.pid = %s AND i.pid = %s;"
            % (base, tax, q(pay_pid), q(ipid))
        )
        key = re.sub(r"[\s-]+", "", ref or "").upper()
        if method in ("bank_transfer", "upi", "cheque") and key and key.isascii():
            plan.sql.append(
                "INSERT INTO bank_references (reference_key, payment_id) SELECT %s, pa.id FROM project_payments pa WHERE pa.pid = %s "
                "ON CONFLICT DO NOTHING;" % (q(key), q(pay_pid))
            )
        plan.remember(PAYMENT_KEY, period_id, "project_payments", pay_pid)

    paid_rows = [p for p in periods.values() if p["payment_status"] == "success"]
    shaved = plan.notes.get("instalments reduced by rounding (minor units)", 0)
    plan.check("projects", len(orders), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'project_orders'")
    plan.check("projects, agreed amount (INR minor)", minor(legacy_price), 0,
               "SELECT coalesce(sum(p.initial_amount), 0) FROM projects p JOIN legacy_import.map m ON m.target_pid = p.pid AND m.source_table = 'project_orders'")
    plan.check("instalments", len(periods), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = '%s'" % INSTALMENT_KEY)
    plan.check("instalments, scheduled (INR minor)", minor(legacy_paid + legacy_open) - expected["tax"] - shaved, 0,
               "SELECT coalesce(sum(i.amount), 0) FROM instalments i JOIN legacy_import.map m ON m.target_pid = i.pid AND m.source_table = '%s'" % INSTALMENT_KEY,
               "legacy amounts of online-paid periods held GST; the new amount is before tax, less the rounding step")
    plan.check("payments (paid periods)", len(paid_rows), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = '%s'" % PAYMENT_KEY)
    plan.check("payments, amount plus tax (INR minor)", minor(legacy_paid), 0,
               "SELECT coalesce(sum(pa.amount + pa.tax), 0) FROM project_payments pa JOIN legacy_import.map m ON m.target_pid = pa.pid AND m.source_table = '%s'" % PAYMENT_KEY)
    plan.check("payments, tax part (INR minor)", expected["tax"], 0,
               "SELECT coalesce(sum(pa.tax), 0) FROM project_payments pa JOIN legacy_import.map m ON m.target_pid = pa.pid AND m.source_table = '%s'" % PAYMENT_KEY)
    plan.check("allocations, amount plus tax (INR minor)", minor(legacy_paid), 0,
               "SELECT coalesce(sum(a.amount + a.tax), 0) FROM payment_allocations a JOIN project_payments pa ON pa.id = a.payment_id "
               "JOIN legacy_import.map m ON m.target_pid = pa.pid AND m.source_table = '%s'" % PAYMENT_KEY)
    plan.check("receipts (one per payment)", len(paid_rows), 0,
               "SELECT count(*) FROM receipts r JOIN project_payments pa ON pa.id = r.payment_id "
               "JOIN legacy_import.map m ON m.target_pid = pa.pid AND m.source_table = '%s'" % PAYMENT_KEY)
    plan.check("unpaid instalments left (INR minor)", minor(legacy_open) - shaved, 0,
               "SELECT coalesce(sum(i.amount - c.covered), 0) FROM instalments i JOIN legacy_import.map m ON m.target_pid = i.pid AND m.source_table = '%s' "
               "CROSS JOIN LATERAL (SELECT coalesce(sum(a.amount), 0) AS covered FROM payment_allocations a WHERE a.instalment_id = i.id) c" % INSTALMENT_KEY,
               "after the rounding step")
    plan.legacy_totals = (legacy_price, legacy_paid, legacy_open)


def plan_content(plan):
    t = plan.t
    cats = {}
    for c in t["blog_categories"]:
        pid, fresh = plan.new_pid("blog_categories", c["id"])
        cats[int(c["id"])] = pid
        if fresh:
            slug = slugify(c["slug"] or c["name"])
            plan.sql.append(
                "INSERT INTO content_categories (pid, slug, texts, position) VALUES (%s, %s, %s::jsonb, 0);"
                % (q(pid), q(slug), q(json.dumps({"en": {"name": line(c["name"], 80, 1) or slug}})))
            )
            plan.remember("blog_categories", c["id"], "content_categories", pid)
    tags = {int(x["id"]): x["name"] for x in t["blog_tags"]}
    post_tags = collections.defaultdict(list)
    for link in t["blog_post_tags"]:
        post_tags[int(link["post_id"])].append(tags.get(int(link["tag_id"])))
    for p in t["blog_posts"]:
        pid, fresh = plan.new_pid("blog_posts", p["id"])
        if not fresh:
            continue
        body = rich(p["content"])
        text = {
            "title": line(p["title"], 150) or "Untitled",
            "excerpt": trim_words(p["excerpt"], 300),
            "body": body,
            "seoTitle": trim_words(p["meta_title"], 70),
            "seoDescription": trim_words(p["meta_description"], 160),
        }
        published = p["status"] == "published"
        when = ts(p["published_at"] or p["created_at"], "ist")
        category = cats.get(int(p["category_id"])) if p["category_id"] is not None else None
        plan.sql.append(
            "INSERT INTO content_posts (pid, slug, texts, category_id, tags, author_name, created_by, published, publish_at,"
            " announced, created_at, updated_at) SELECT %s, %s, %s::jsonb, (SELECT id FROM content_categories WHERE pid = %s), %s::jsonb,"
            " 'Arknox', %s, %s, %s, true, %s, %s;"
            % (q(pid), q(slugify(p["slug"] or p["title"])), q(json.dumps({"en": text})), q(category),
               q(json.dumps([x for x in post_tags[int(p["id"])] if x])), q(SYSTEM_PID), q(published),
               when if published else "NULL", ts(p["created_at"], "ist"), ts(p["updated_at"], "ist"))
        )
        plan.remember("blog_posts", p["id"], "content_posts", pid)
    plan.check("blog categories", len(t["blog_categories"]), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'blog_categories'")
    plan.check("blog posts", len(t["blog_posts"]), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'blog_posts'")
    if t["faqs"]:
        gpid, fresh = plan.new_pid("faqs:group", 0)
        if fresh:
            plan.sql.append("INSERT INTO content_faq_groups (pid, texts, position) VALUES (%s, %s::jsonb, 0);" % (q(gpid), q(json.dumps({"en": {"name": "General"}}))))
            plan.remember("faqs:group", 0, "content_faq_groups", gpid)
        for n, f in enumerate(sorted(t["faqs"], key=lambda r: int(r["id"]))):
            pid, fresh = plan.new_pid("faqs", f["id"])
            if fresh:
                plan.sql.append(
                    "INSERT INTO content_faqs (pid, group_id, texts, shown, position) SELECT %s, g.id, %s::jsonb, false, %d "
                    "FROM content_faq_groups g WHERE g.pid = %s;"
                    % (q(pid), q(json.dumps({"en": {"question": line(f["question"], 300) or "", "answer": (f["answer"] or "").strip()}})), n, q(gpid))
                )
                plan.remember("faqs", f["id"], "content_faqs", pid)
    plan.check("FAQs", len(t["faqs"]), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'faqs'")
    links = jload(next((s["value"] for s in t["settings"] if s["key"] == "social_media_settings"), "{}")).get("links") or []
    known = {"facebook", "instagram", "x", "linkedin", "youtube", "github", "whatsapp"}
    ok = 0
    for n, link in enumerate(links):
        platform = str(link.get("platform", "")).strip().lower()
        platform = "x" if platform in ("twitter", "x") else platform
        url = str(link.get("url", "")).strip()
        if platform in known and re.fullmatch(r'https://[^\s<>"]+', url) and len(url) <= 300:
            pid, fresh = plan.new_pid("social_links", n)
            ok += 1
            if fresh:
                plan.sql.append("INSERT INTO social_links (pid, platform, url, active) VALUES (%s, %s, %s, true);" % (q(pid), q(platform), q(url)))
                plan.remember("social_links", n, "social_links", pid)
    plan.check("social links", len(links), len(links) - ok, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'social_links'",
               "a platform or address the new site does not accept")


def plan_store(plan):
    t = plan.t
    cats = {}
    for c in t["product_categories"]:
        pid, fresh = plan.new_pid("product_categories", c["id"])
        cats[int(c["id"])] = pid
        if fresh:
            slug = slugify(c["slug"] or c["name"])
            plan.sql.append(
                "INSERT INTO store_categories (pid, slug, name_en, position) VALUES (%s, %s, %s, 0);"
                % (q(pid), q(slug), q(line(c["name"], 80, 2) or slug.title()))
            )
            plan.remember("product_categories", c["id"], "store_categories", pid)
    for p in t["source_code_products"]:
        pid, fresh = plan.new_pid("source_code_products", p["id"])
        if not fresh:
            continue
        summary = trim_words(re.sub(r"<[^>]+>", " ", p["short_description"] or ""), 300) or trim_words(re.sub(r"<[^>]+>", " ", p["description"] or ""), 300)
        category = cats.get(int(p["category_id"])) if p["category_id"] is not None else None
        plan.sql.append(
            "INSERT INTO store_products (pid, slug, category_id, title_en, summary_en, description_en, currency, price, status, by_pid, by_name, created_at, updated_at) "
            "SELECT %s, %s, (SELECT id FROM store_categories WHERE pid = %s), %s, %s, %s, 'INR', %d, 'inactive', %s, %s, %s, %s;"
            % (q(pid), q(slugify(p["slug"] or p["title"])), q(category), q(line(p["title"], 150, 2)), q(summary),
               q(rich(p["description"])), minor(p["price"]), q(SYSTEM_PID), q(ACTOR), ts(p["created_at"], "ist"), ts(p["updated_at"], "ist"))
        )
        plan.remember("source_code_products", p["id"], "store_products", pid)
    plan.check("store categories", len(t["product_categories"]), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'product_categories'")
    plan.check("store products", len(t["source_code_products"]), 0, "SELECT count(*) FROM legacy_import.map WHERE source_table = 'source_code_products'")


def plan_dropped(plan):
    t = plan.t
    periods = {int(p["id"]) for p in t["payment_periods"]}
    razor = {o["order_id"]: o for o in t["razorpay_orders"]}
    used = {pid for pid in periods if any(int(r["payment_id"]) == pid for r in t["online_payments"])}
    gateway = [r for r in t["online_payments"] if int(r["payment_id"]) in periods]
    orphan = [r for r in t["online_payments"] if int(r["payment_id"]) not in periods]
    orphan_sum = D0
    for r in orphan:
        details = jload(r["payment_details"])
        order = razor.get(details.get("razorpay_order_id"))
        orphan_sum += Decimal(str(details["total_amount"])) if "total_amount" in details else (Decimal(order["amount"]) if order else D0)
    lost_offline = [o for o in t["offline_payments"] if int(o["payment_id"]) not in periods]
    open_orders = [o for o in t["razorpay_orders"] + t["cashfree_orders"] if o["status"] != "completed"]
    store = [o for o in t["store_orders"] + t["product_orders"]]
    store_paid = [o for o in store if o["payment_status"] == "completed"]
    plan.dropped = {
        "online_payments rows on existing periods": len(gateway),
        "  of which became a payment (one per period)": len(used),
        "  of which duplicate writes of the same payment": len(gateway) - len(used),
        "online_payments rows for periods that no longer exist": len(orphan),
        "  their total (INR, test-size payments)": str(orphan_sum),
        "offline payments for periods that no longer exist": len(lost_offline),
        "  offline total (INR)": str(sum(Decimal(o["amount"]) for o in lost_offline)),
        "gateway orders never completed (abandoned checkouts)": len(open_orders),
        "store orders + product orders": len(store),
        "  completed ones": len(store_paid),
        "  completed store total (INR)": str(sum(Decimal(o.get("total_amount") or o["price"]) for o in store_paid)),
    }


def connection_env(url_text):
    u = urlparse(url_text)
    env = dict(os.environ)
    env.update(PGHOST=u.hostname or "", PGPORT=str(u.port or 5432), PGUSER=unquote(u.username or ""),
               PGPASSWORD=unquote(u.password or ""), PGDATABASE=(u.path or "/postgres").lstrip("/") or "postgres")
    query = dict(p.split("=", 1) for p in (u.query or "").split("&") if "=" in p)
    if "sslmode" in query:
        env["PGSSLMODE"] = query["sslmode"]
    return env, u.hostname or ""


def psql_exe():
    local = os.path.join(os.environ.get("LOCALAPPDATA", ""), "arknox-dev", "pg", "pgsql", "bin", "psql.exe")
    return local if os.path.exists(local) else "psql"


def run_psql(env, args, text=None):
    result = subprocess.run([psql_exe(), "-X", "-q", "-v", "ON_ERROR_STOP=1", *args], env=env, input=text,
                            capture_output=True, text=True, encoding="utf8")
    return result


def redact(text):
    text = re.sub(r"\(([^()]*)\)=\(([^()]*)\)", "(…)=(…)", text)
    return re.sub(r"'[^']{0,200}'", "'…'", text)


def scalar(env, sql):
    result = run_psql(env, ["-At", "-c", sql])
    if result.returncode:
        raise SystemExit("query failed: " + redact(result.stderr)[:300])
    return result.stdout.strip()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--dump", required=True)
    parser.add_argument("--db-env", default="DATABASE_URL")
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--remove-qa", action="store_true")
    parser.add_argument("--allow-remote", action="store_true")
    args = parser.parse_args()

    url = os.environ.get(args.db_env)
    if not url:
        raise SystemExit("set %s" % args.db_env)
    env, host = connection_env(url)
    if host not in ("localhost", "127.0.0.1", "::1") and not args.allow_remote:
        raise SystemExit("refusing a remote database without --allow-remote")

    tables = read_dump(args.dump)
    have = scalar(env, "SELECT to_regclass('legacy_import.map') IS NOT NULL")
    mapped = {}
    if have == "t":
        for row in scalar(env, "SELECT source_table || '|' || source_id || '|' || target_pid FROM legacy_import.map WHERE target_table <> 'organizations'").splitlines():
            source, source_id, pid = row.split("|")
            mapped.setdefault((source, int(source_id)), pid)
    emails = set(scalar(env, "SELECT lower(email) FROM users").splitlines())
    if args.remove_qa:
        emails -= set(QA_EMAILS)
    identity = scalar(env, "SELECT CASE WHEN to_regclass('public.oauth_identities') IS NOT NULL THEN 'oauth' ELSE 'google' END")
    plan = build(tables, mapped, emails)

    script = ["BEGIN;", "SET LOCAL lock_timeout = '10s';", "CREATE SCHEMA IF NOT EXISTS legacy_import;",
              "CREATE TABLE IF NOT EXISTS legacy_import.map (source_table text NOT NULL, source_id bigint NOT NULL, "
              "target_table text NOT NULL, target_pid uuid NOT NULL, PRIMARY KEY (source_table, source_id, target_table));"]
    if args.remove_qa:
        script += qa_removal()
    for statement in plan.sql:
        if isinstance(statement, tuple):
            _, pid, subject = statement
            if identity == "oauth":
                statement = "INSERT INTO oauth_identities (user_id, provider, subject, opened_account) SELECT u.id, 'google', %s, true FROM users u WHERE u.pid = %s;" % (q(subject), q(pid))
            else:
                statement = "INSERT INTO google_identities (user_id, subject) SELECT u.id, %s FROM users u WHERE u.pid = %s;" % (q(subject), q(pid))
        script.append(statement)
    script.append("CREATE TEMP TABLE recon (item text, legacy numeric, dropped numeric, expected numeric, actual numeric, why text) ON COMMIT DROP;")
    for item, legacy, dropped, actual, why in plan.expect:
        script.append("INSERT INTO recon SELECT %s, %s, %s, %s, (%s), %s;" % (q(item), legacy, dropped, legacy - dropped, actual, q(why)))
    script.append("SELECT 'invariants: payments without matching parts', count(*) FROM project_payments pa WHERE pa.amount <> (SELECT coalesce(sum(a.amount), 0) FROM payment_allocations a WHERE a.payment_id = pa.id);")
    script.append("DO $$ BEGIN IF EXISTS (SELECT 1 FROM recon WHERE expected <> actual) THEN RAISE EXCEPTION 'reconciliation failed'; END IF; END $$;")
    script.append("SELECT pa.method, count(*) AS payments, sum(pa.amount) AS amount, sum(pa.tax) AS tax FROM project_payments pa JOIN legacy_import.map m ON m.target_pid = pa.pid AND m.source_table = '%s' GROUP BY 1 ORDER BY 1;" % PAYMENT_KEY)
    script.append("SELECT item, legacy, dropped, expected, actual, CASE WHEN expected = actual THEN 'ok' ELSE 'MISMATCH' END AS result, why FROM recon ORDER BY item;")
    script.append("COMMIT;" if args.apply else "ROLLBACK;")

    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "import.sql")
        with open(path, "w", encoding="utf8") as handle:
            handle.write("\n".join(script))
        result = run_psql(env, ["-f", path])
    print("mode:", "APPLY (committed)" if args.apply else "DRY RUN (rolled back)")
    print("target host is local:", host in ("localhost", "127.0.0.1", "::1"))
    print(redact(result.stdout))
    if result.returncode:
        print("FAILED:", redact(result.stderr)[:1500])
        sys.exit(1)
    for note, count in sorted(plan.notes.items()):
        print("note:", note, count)
    for name, count in plan.dropped.items():
        print("dropped:", name, count)
    print("not moved at all, by table (legacy rows):", json.dumps({k: len(v) for k, v in tables.items() if k in NOT_MOVED}))


NOT_MOVED = {
    "admins", "admin_2fa_attempts", "admin_remember_tokens", "cron_jobs", "cron_logs", "email_otp_verification", "phone_otp_verification",
    "migrations", "password_reset_tokens", "payment_security_keys", "user_remember_tokens", "employees", "admin_messages", "messages",
    "images", "portfolio_projects", "portfolio_project_images", "video_testimonials", "offline_payment_settings", "product_files",
    "product_orders", "store_orders", "product_downloads", "settings",
}


def qa_removal():
    emails = ", ".join(q(e) for e in QA_EMAILS)
    return [
        "CREATE TEMP TABLE qa_users ON COMMIT DROP AS SELECT id FROM users WHERE lower(email) IN (%s);" % emails,
        "CREATE TEMP TABLE qa_orgs ON COMMIT DROP AS SELECT DISTINCT organization_id AS id FROM memberships WHERE user_id IN (SELECT id FROM qa_users) "
        "AND organization_id NOT IN (SELECT organization_id FROM memberships WHERE user_id NOT IN (SELECT id FROM qa_users));",
        "DELETE FROM billing_profiles WHERE organization_id IN (SELECT id FROM qa_orgs);",
        "DELETE FROM client_profiles WHERE organization_id IN (SELECT id FROM qa_orgs);",
        "DELETE FROM organizations WHERE id IN (SELECT id FROM qa_orgs);",
        "DELETE FROM users WHERE id IN (SELECT id FROM qa_users);",
        "DELETE FROM contact_messages WHERE name LIKE 'QA Test%';",
        "SELECT 'qa clients left', count(*) FROM users WHERE lower(email) IN (%s);" % emails,
        "SELECT 'qa contact messages left', count(*) FROM contact_messages WHERE name LIKE 'QA Test%';",
    ]


if __name__ == "__main__":
    main()
