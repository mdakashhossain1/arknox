# Prepaid client balance: is it a regulated payment instrument or e-money?

Research notes, read on 24 Dec 2026. This is research, not legal advice. Nothing here is certain.
Before launch, have an Indian lawyer and a chartered accountant confirm the Indian points, and a
local lawyer confirm each market where we sell to consumers.

Facts assumed: Arknox is an Indian software seller with worldwide clients. Clients top up an
in-account balance (Razorpay card/UPI or bank transfer). The balance pays only Arknox's own bills
(projects, hosting, store products) and is auto-applied to instalments. No cash-out, no refund
(owner policy of 24 Dec 2026: money can only be reused on other Arknox work). Staff can adjust the
balance with a reason. Money sits in Arknox's normal bank account.

## Conclusion in plain words

1. India: as described, the balance looks like a closed-system advance. RBI's own definition of a
   closed-system PPI is "purchase of goods and services from that entity only", no cash withdrawal,
   no payment for third parties, and RBI says such instruments are not payment systems needing its
   authorisation. Our facts match that wording.
2. This holds only while the balance stays closed. The moment a client can withdraw it, send it to
   another person, or spend it on a third party's product, it looks like a semi-closed PPI, which needs
   RBI authorisation. Treat those as hard "never" rules.
3. The "store products" part is the main trap. If the store ever sells another seller's product and the
   balance pays for it, the closed-system argument weakens.
4. EU and UK: a balance usable only with the issuer is, on the sources I read, outside e-money and
   payment services (limited-network exclusion, and the FCA's view on single-retailer gift cards). The
   EU PSD3/PSR is still moving. Unverified: I could not open the EUR-Lex or legislation.gov.uk texts
   (bot block); EU statements below come from the EBA guidelines, the FCA site and search summaries.
5. US, UAE, Singapore: closed-loop or single-purpose stored value is excluded or lightly treated in all
   three, usually with conditions (US: $2,000 per day cap). UAE and Singapore are Unverified from the
   official text (rulebook blocked, Act not opened).
6. The "no refund" rule is the bigger risk than licensing. It is not a licensing problem, but
   consumer-protection law (EU unfair-terms list, UK, US state gift-card and escheat laws, Indian
   unfair-contract rules) can void or limit forfeiture, mainly against individuals (not businesses).
   Unverified for most countries.
7. India GST: CBIC Circular 243/37/2024-GST says transactions in vouchers are not a supply, and unredeemed
   voucher value (breakage) is not taxable. It is Unverified whether a plain account balance counts as a
   "voucher", and the old voucher time-of-supply rule was omitted from 1 Oct 2025. Get a CA to decide
   whether GST is charged on top-up (advance) or on use. Design so either works.
8. India Companies Act: Unverified (secondary sources only). If Arknox is a company, advances kept more
   than 365 days without being appropriated to specific services may be treated as "deposits". Check
   this before choosing "balance never expires".
9. Expiry is a trade-off: no expiry avoids the "forfeited money" argument but creates a permanent
   liability and unclaimed-property exposure in some US states. A long expiry (5+ years, with notices)
   matches US gift-card law and is the safer middle.
10. Staff adjustments are a control risk: a manual credit with no reason is a hidden cash-equivalent. Every
    adjustment needs reason, actor, approver, source, and an audit entry; adjustments never create cash-out.
11. Recommended wording: "Arknox Credit can only be used to pay Arknox invoices. It cannot be withdrawn,
    refunded, transferred, or used to pay anyone else." Show it at top-up, in the terms, and on the balance screen.
12. Recommended product rule: the balance is a ledger of prepayments for Arknox services, not a wallet. No
    "send", "withdraw", "gift", "pay other", no balance-to-balance transfer.
13. Overall: low licensing risk if rules 2, 3, 12 hold; medium consumer/tax risk until the "no refund"
    rule, expiry and GST treatment are reviewed by local professionals.
14. Unverified marks below mean "not confirmed from an official source I could open". Each is listed again in
    the Open points section.
15. Next step: send this note, the top-up terms draft and the GST question to the CA and a lawyer.

## 1. India

### 1.1 RBI Master Directions on PPIs

Source: Reserve Bank of India, Master Directions on Prepaid Payment Instruments (PPIs),
RBI/DPSS/2021-22/82, dated 27 Aug 2021, page shows later updates (the latest label reads "Updated as
on September 30, 2026"). URL: https://www.rbi.org.in/scripts/bs_viewmasdirections.aspx?id=12156
(read 24 Dec 2026, full text indexed and searched).

- Issued under Section 18 read with Section 10(2) of the Payment and Settlement Systems Act, 2007.
- Para 1 (introduction): no entity can set up and operate payment systems for PPIs without prior
  approval/authorisation of RBI.
- Para 2.1, Closed System PPIs: "issued by an entity for facilitating the purchase of goods and services
  from that entity only and do not permit cash withdrawal. These instruments cannot be used for payment
  or settlement for third party services. The issuance or operation of such instruments is not classified
  as a payment system requiring approval / authorisation by RBI and are, therefore, not regulated or
  supervised by RBI."
- The footnote repeats that closed-system PPIs were the earlier category that does not need
  authorisation; the semi-closed category (a group of identified merchants) does.
- Para 9.1 (Small PPIs) and para 9.2 (Full-KYC PPIs) show what authorised PPIs look like: KYC tiers,
  Rs 10,000 / Rs 2,00,000 limits, cash-withdrawal or fund-transfer options. That is the regime we want to
  stay outside of.
- Para 13 (validity and redemption), for authorised PPIs only but a useful benchmark:
  13.1 minimum validity of one year from the last load; 13.2 warning during the 45 days before expiry;
  13.3 a non-bank issuer cannot move the outstanding balance to profit and loss for at least three years
  after expiry, and must pay a refund to a bank account if the holder asks after expiry.
  This does not bind a closed-system issuer, but shows RBI's view of fair treatment of unused balances.
- Para 14.3: refunds of failed/cancelled transactions go back to the PPI.

Unverified: the "Updated as on September 30, 2026" change was not identified; the text read may include
changes I did not spot. Re-read the PDF version and check any change on closed-system PPIs.

### 1.2 Payment and Settlement Systems Act, 2007

- Section 2(1)(i) defines "payment system" (a system enabling payment between payer and beneficiary,
  involving clearing, payment or settlement service, or all of them; explanation includes credit card,
  debit card, smart card and money transfer operations). Source read: RBI FAQ on the PSS Act,
  https://www.rbi.org.in/scripts/faqview.aspx/Scripts/FAQView.aspx?Id=73 (via search summary, read
  24 Dec 2026), and the Act copy on https://website.rbi.org.in/documents/d/rbi/payment-and-settlement-systems-act-2007.
  Unverified: I did not open the India Code text myself; RBI says its copies may differ from the Gazette.
- The test RBI applies is functional: does the entity perform clearing, settlement or payment between
  parties. A balance that only pays the issuer's own bills involves no third-party beneficiary and no
  settlement for others. That is why para 2.1 excludes it.
- Unverified: the "advances for goods and services of the issuer" exclusion you asked about. I found no
  separate exclusion clause with that name. The relevant text is para 2.1 above (closed system), and the
  GST treatment in 1.3. Do not quote it as a statutory exclusion until a lawyer confirms.

### 1.3 GST treatment

Sources read 24 Dec 2026:

- CBIC Circular No. 243/37/2024-GST, 31 Dec 2024, "Clarification on various issues pertaining to GST
  treatment of vouchers": https://gstcouncil.gov.in/sites/default/files/2025-01/circular-no-243-2024.pdf
  (full text extracted).
  - Para 3.1 quotes s.2(118): a voucher is an instrument where there is an obligation to accept it as
    consideration or part consideration for a supply, and the goods/services or their potential suppliers
    are indicated on the instrument or in its terms.
  - Para 3.4: a voucher that is a pre-paid instrument recognised by RBI and used to settle an obligation
    is "money" (s.2(75)), so not goods or services.
  - Para 3.5-3.6: a voucher that is not an RBI-recognised PPI is an actionable claim (entry 6 of Schedule III),
    also neither goods nor services.
  - Para 3.7: either way, transactions in the voucher itself are not a supply; the underlying supply for which
    the voucher is used may be taxable.
  - Para 6.2: unredeemed voucher value (breakage) is not consideration for any supply and is not taxable
    under s.9(1) CGST Act.
- CGST Act s.12 (goods): https://taxinformation.cbic.gov.in/content/html/tax_repository/gst/acts/2017_CGST_act/active/chapter4/section12_v1.00.html
  Sub-section (4) (vouchers: time of supply at issue if the supply is identifiable, else redemption) was
  omitted w.e.f. 01.10.2025 by s.122 of the Finance (No. 7) Act, 2025.
- CGST Act s.13 (services): https://taxinformation.cbic.gov.in/content/html/tax_repository/gst/acts/2017_CGST_act/active/chapter4/section13_v1.00.html
  s.13(2): time of supply is the earliest of invoice date (if issued in time) or payment receipt; (4) shows as
  omitted. Unverified: the effective date of the s.13(4) omission was not visible; I assume it matches s.12(4).
  s.13(2)(a): for services, receipt of an advance can trigger GST at receipt.

What this means (my reading, Unverified): Arknox sells services (and some goods). If a top-up is treated as
an advance towards a supply of services, GST is due on receipt under s.13(2). If it is a voucher, the circular
says the voucher is not a supply and GST falls on the underlying supply at redemption. The circular does not
say whether a plain account balance (no instrument) is a voucher. Because s.12(4)/13(4) are gone, no
special voucher timing rule applies now. This is a point for the CA.

Receipt and refund vouchers: s.31(3)(d) (receipt voucher on advance) and s.31(3)(e) (refund voucher where
no supply follows), with Rules 50 and 51, per secondary sources (Masters India, CBIC rule page titles from
search). Unverified: I could not open s.31 and Rule 51 (CBIC server error). Rule 50:
https://taxinformation.cbic.gov.in/content/html/tax_repository/gst/rules/cgst_rules/active/chapter6/rule50_v1.00.html

Export clients: services to a foreign client can be zero-rated exports of services under IGST Act s.2(6)
and s.16 if the conditions are met (including payment in convertible foreign exchange). Unverified,
not read; ask the CA, and ask about FEMA/FIRC paperwork for foreign top-ups.

If tax was charged on a top-up and the money is later never used, tax and money must still reconcile
(credit note or refund voucher). "No refund" and "GST kept" together is hard to defend. Unverified.

### 1.4 Companies Act advance rule

Secondary sources (ICSI/ICAI notes, Taxmann) say Rule 2(1)(c) of the Companies (Acceptance of Deposits)
Rules, 2014 excludes advances for supply of goods/services only if appropriated against that supply within
365 days of acceptance; otherwise the advance becomes a "deposit". Searched 24 Dec 2026, not read in the
official rules. Unverified. It applies only if Arknox is a company. A balance that sits unused for a year is
the exact case. Action: ask the CA whether Arknox falls under it and how to document "appropriation".

### 1.5 What makes it safe or unsafe in India

| Safe (closed system) | Unsafe (moves toward semi-closed PPI) |
| :--- | :--- |
| Pays only Arknox invoices | Pays any third party, including store items sold by other sellers |
| No cash-out, no refund to bank | Withdrawal to bank/UPI, "refund to source" as a feature |
| Not transferable between accounts | Send to another user, gift, split, family wallet |
| Staff cannot convert to cash | Staff payout, cashback paid out, referral cash |
| Terms say "credit for Arknox services" | Marketing it as "wallet", "money", "pay anywhere" |
| One legal entity is issuer and seller | Group companies or partners accepting it |

Wording note: RBI para 2.1 says "from that entity only". If a group company or reseller ever accepts the
balance, we are no longer "that entity only".

## 2. EU and UK

### 2.1 E-money definition

Directive 2009/110/EC (EMD2), Article 2(2): electronic money is electronically (including magnetically)
stored monetary value representing a claim on the issuer, issued on receipt of funds for the purpose of
making payment transactions, and accepted by a natural or legal person other than the issuer. Source read via
search summary of https://www.legislation.gov.uk/eudr/2009/110/article/2/data.htm on 24 Dec 2026.
Unverified: I could not open EUR-Lex or legislation.gov.uk (bot protection), so the wording above is from a
search summary, not a full read.

EBA Q&A 2022_6336 (https://eba.europa.eu/single-rule-book-qa/qna/view/publicId/2022_6336, read 24 Dec
2026) discusses the "accepted by a person other than the issuer" condition. The answer text is not in the page
body I extracted; a search summary says the Commission reads it as implying transferability and voluntary
acceptance. Unverified.

My reading: a balance spendable only with Arknox, with no third-party acceptor, fails the "accepted by a
person other than the issuer" element, so it is not e-money. Unverified.

### 2.2 Payment services and the limited-network exclusion

- PSD2, Directive (EU) 2015/2366, Article 3(k): exclusion for instruments usable only in a limited way
  (limited network of providers, issuer premises, or a very limited range of goods/services), and Article
  37(2): notify the authority if payment transactions exceed EUR 1 million in 12 months.
- EBA Guidelines on the limited network exclusion, EBA/GL/2022/02, 24 Feb 2022, applicable 1 June 2022:
  https://www.eba.europa.eu/regulation-and-policy/payment-services-and-electronic-money/guidelines-limited-network-exclusion-under-psd2
  (page read 24 Dec 2026). I read the full final report text. Key points: Guideline 2 criteria for a limited
  network (direct contract with each provider, maximum number of providers, common brand); Guideline 3
  (issuer premises means physical premises, not online stores); Guideline 4 (very limited range of goods/
  services needs a functional connection); Guideline 5 (if a regulated firm runs an excluded product it must
  tell users the product is not regulated and has no PSD2 protection); and the report notes the issuer itself
  may be a provider in the limited network (Guideline 1.13).
- A single-seller balance is the simplest case of "limited"; the FCA says retailer-only gift cards are not
  payment instruments at all (below).
- PSD3/PSR: a provisional agreement was reported on 27 Nov 2025 (law-firm summaries, e.g.
  https://www.taylorwessing.com/en/insights-and-events/insights/2025/11/eu-lawmakers-strike-a-deal-on-payments-reforms).
  Reported: the limited-network exclusion stays with minor clarifications. Unverified: final adoption and
  publication; I found no official source.

### 2.3 UK

- Electronic Money Regulations 2011 and Payment Services Regulations 2017, Schedule 1 Part 2, para 2(k)
  (limited network). Unverified: I could not open the legislation.gov.uk texts.
- FCA page, Limited Network Exclusion (first published 19 Sep 2017, last updated 03 May 2024):
  https://www.fca.org.uk/firms/limited-network-exclusion (read 24 Dec 2026). A firm relying on the exclusion
  must notify the FCA if the total value of payment transactions in a 12-month period exceeds EUR 1 million;
  notify within 28 days of the condition being met.
- FCA policy statement/instrument FCA 2021/44 (PERG changes): per a search summary, FCA's view is that basic
  retailer-only gift cards, redeemable only for that retailer's own goods or services, are not payment
  instruments under the PSRs 2017. Unverified: I did not open the instrument or PERG 15 text myself (the
  handbook site did not render).

### 2.4 Consumer-law side (no-refund, forfeiture)

- Council Directive 93/13/EEC (unfair terms), Annex point 1(d): terms permitting the seller to retain sums paid
  by the consumer where the consumer decides not to conclude or perform the contract, without giving the
  consumer a corresponding right to compensation where the seller cancels, may be unfair. Source: archived
  copy at https://legislation.gov.uk/eudr/1993/13/annexes, read via search summary 24 Dec 2026.
  Unverified: exact wording not read in full; the Annex is only an indicative list.
- Unverified (from memory, not read): Consumer Rights Directive 2011/83/EU (Art. 9 14-day withdrawal; Art.
  16(a) service fully performed exception), UK Consumer Contracts Regulations 2013 and Consumer Rights Act
  2015 Schedule 2 (grey list). Consumer rules apply to individuals buying for personal use, not businesses.
- Unverified: EU VAT on prepayments (Directive 2006/112/EC arts. 65, 30a-30b, 73a, single- vs multi-purpose
  vouchers) and non-EU seller VAT registration (OSS). Ask a tax adviser before selling to EU consumers.

## 3. Other markets, one line each

- United States, federal (FinCEN): closed-loop prepaid access is excluded from the "prepaid program" definition
  if no more than $2,000 can be associated with a device or vehicle on any day, 31 CFR 1010.100(ff)(4)(iii)(A);
  closed-loop is defined in 31 CFR 1010.100(kkk); FinCEN says refunds of de minimis amounts required by state law
  do not break the exclusion. Source: https://www.fincen.gov/resources/statutes-regulations/guidance/frequently-asked-questions-regarding-prepaid-access
  (read 24 Dec 2026). Unverified: I did not read the current eCFR text.
- United States, CFPB Regulation E 12 CFR 1005.20: gift-card rules need an expiry of at least five years from issue
  or last load (para (e)); exclusions in (b) include reloadable cards not marketed as gift cards and loyalty/
  award/promotional cards. Source: https://www.law.cornell.edu/cfr/text/12/1005.20 (read 24 Dec 2026). Applies to
  consumer products (personal, family, household purposes); applicability to our balance is Unverified.
- United States, states: money-transmitter licensing generally does not cover closed-loop stored value, and
  unclaimed-property (escheat) law treats gift cards differently state by state; many states exempt gift cards
  with conditions (often no expiry and no fees), others do not (e.g. Delaware's 2017 rewrite). Sources are law-firm
  articles only (Morgan Lewis, Alston, National Law Review), searched 24 Dec 2026. Unverified for each state.
- UAE: CBUAE Stored Value Facilities Regulation (Circular 6/2020) exempts "single-purpose" SVFs (issuer
  undertakes to supply its own goods or services), and CBUAE can declare an SVF not exempt. From law-firm and
  adviser summaries (Latham & Watkins, PwC). Unverified: CBUAE rulebook returned HTTP 403; I did not confirm the
  later Retail Payment Services and Card Schemes regulation.
- Singapore: Payment Services Act 2019, "limited purpose e-money" (usable only for the issuer's own or related
  group goods/services, or defined premises) is excluded from regulation; MAS FAQ (7 Mar 2022):
  https://www.mas.gov.sg/-/media/mas-media-library/regulation/faqs/PD/faqs-on-payment-services-act-2019/Payment-Services-Act-FAQ--7-March-2022.pdf
  Unverified: the PDF text did not extract; the point is from search summaries and the Act at
  https://sso.agc.gov.sg/Act/PSA2019, not opened.

## 4. Risks of unused-balance accounting

| Risk | What I found | Source quality |
| :--- | :--- | :--- |
| Unclaimed property / escheat | US states may require reporting unredeemed balances after a dormancy period; gift-card exemptions vary and often depend on no expiry or fees. India: I found no general escheat rule for private company customer advances (RBI para 13.3 covers authorised PPIs only). | US: secondary. India: Unverified. |
| Expiry | US Reg E: five years minimum for gift cards (consumer). RBI para 13.1: one year from last load (authorised PPIs only). | Official, but not binding on us except where consumer rules apply |
| Account closure | A closed account with a balance is a forfeiture event. RBI para 13.3 and EU unfair-terms 1(d) show regulators dislike forfeiture without a route to claim. Safer: let the client use the balance on pending work first, notify, then a long claim window. | Mixed; design judgement |
| Companies Act advance rule | Advance not appropriated to a specific supply within 365 days may count as a deposit. | Secondary. Unverified |
| GST on advance | s.13(2) triggers GST on receipt of an advance for services; voucher time-of-supply rules s.12(4)/13(4) omitted from 1 Oct 2025; Circular 243/2024 treats breakage as non-taxable. | Official text read |
| Credit note / refund voucher | s.31(3)(d)/(e) and Rules 50/51 for advance receipt and no-supply refund. | Secondary. Unverified |
| Revenue recognition | Unused balance is a liability (deferred revenue), not income, until used or legally released. Accounting-standard point (Ind AS 115), not researched. | Unverified |
| Chargebacks and disputes | Card top-ups can be charged back after the balance is spent; Razorpay terms apply. Not researched. | Unverified |

## 5. Design rules for the balance feature

### Forbid in the product

1. No withdrawal, payout, "refund to bank/UPI/card", or refund-to-source as a self-service or staff action.
2. No transfer between accounts, no gifting, no sharing balances across organisations, no resale.
3. No use on anything but Arknox's own invoices. Each billable item type must carry an "own-service" flag; the
   payment step rejects any third-party seller item (check this before adding marketplace items).
4. No interest, rewards or cashback paid into the balance as cash equivalent; promotional credit must be a
   separate bucket, non-withdrawable, with its own expiry.
5. No "wallet" naming in UI or marketing; call it "Arknox Credit" or "Prepaid balance".
6. No acceptance by group companies or partners without legal review.
7. No negative balances or credit (it becomes a loan).
8. No balance used to pay a third party's bills, taxes, or government fees on a client's behalf.
9. A top-up is available only after the client accepts the balance terms (store acceptance with version and time).

### Say in the terms and on the screen

- Top-up screen, before payment: "This adds Arknox Credit. It can only pay Arknox invoices. It cannot be
  withdrawn, refunded, transferred, or used to pay anyone else." Add the tax statement the CA approves.
- Balance screen: current balance per currency, expiry date of each top-up (if any), a link to the terms, and
  a ledger of top-ups and uses.
- Terms: balance is a prepayment for Arknox services, no cash value; no refund and no transfer; auto-applied to
  instalments in due-date order; what happens on account closure and on expiry; how to ask a question or dispute;
  governing law and consumer carve-out ("nothing here limits rights you have by law"). English text is
  authoritative; legal text is not machine-translated (project rule).
- Show the consumer carve-out only after a lawyer wrote it for each market.
- All screen text goes through Paraglide, and the API returns error codes, not sentences (project rules).

### Keep staff adjustments safe

Each adjustment records: row `pid` of the ledger entry (never the row `id`), account `pid`, actor, approver
(second person above a threshold), amount in integer minor units with ISO currency code, direction (credit or
debit), reason code and free-text reason, linked evidence (invoice, support case, payment reference), time in
UTC, and the balance before and after. Entries are append-only; a mistake is corrected by a new reversing
entry. Staff can never create a cash payout, and a credit cannot be larger than an evidenced amount without
approval. Alert on repeated or large adjustments.

### Ledger and tax data (so any tax answer still works)

- One ledger line per top-up with: gross amount, currency, payment method and reference, tax treatment flag
  (advance with GST / no tax at top-up), receipt voucher number if issued, and top-up date.
- Allocation: record which top-up funds which invoice (FIFO), so an advance, a credit note or an expiry can be
  traced to the original payment.
- Store the client's country, business or consumer flag, and tax IDs at time of top-up.
- Currency: each balance is in one currency; no silent conversion. Conversion rules in the terms.
- Top-ups by bank transfer: match to the client by reference before crediting; unmatched money is held outside
  the balance.

### Expiry and closure policy to decide (owner and lawyer)

- Recommended starting point: balance lasts at least five years from the last top-up, with three warning
  notices; on closure the client may use it on open work first; any remaining value is held for a stated claim
  period. Reason: this lines up with US gift-card law and RBI's one-year/three-year benchmarks. Owner decision;
  record it in the feature spec under `docs/specs`.
- Sell to businesses only where consumer rules would otherwise make "no refund" unsafe (EU, UK, some US states);
  collect a business declaration. Design option, Unverified.

## Open points (all marked Unverified above)

1. India Code text of PSS Act s.2(1)(i) and s.4 not read.
2. What changed in the RBI PPI Master Directions "Updated as on September 30, 2026".
3. GST: balance as a "voucher" or as an "advance"; effective date of s.13(4) omission; s.31(3)(d)/(e) and Rule 51.
4. Export of services and FEMA paperwork for foreign top-ups.
5. Companies Act 365-day advance rule and whether Arknox is a company.
6. EU: EMD2 Art. 2(2), PSD2 Art. 3(k)/37(2) texts, CRD, EU VAT voucher rules, PSD3/PSR final adoption.
7. UK: EMRs 2011, PSRs 2017 Sch. 1, FCA 2021/44 wording, Consumer Rights Act 2015.
8. US: current eCFR text, state money-transmitter and escheat rules, Reg E applicability.
9. UAE: CBUAE rulebook text; Singapore: PS Act text and MAS FAQ answer.
10. Accounting treatment (Ind AS 115) and Razorpay/chargeback terms.
