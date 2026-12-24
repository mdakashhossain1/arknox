# Arknox product

## Goal

Launch Arknox as its own platform: one account and one panel for the company's services,
with new services added over time (email, WhatsApp, SMS OTP, automation, PDF tools, AI
website builder, booking, public APIs).

## Principles

1. Reuse proven business rules, not old structure or screens.
2. Our own navigation and flows, designed end to end. No copy of another product.
3. Secure by design: organization scoping, least privilege, audit log, no carried-over holes.
4. Ready-made, tested components and libraries before hand-written code.
5. Fast and cheap to run; free tiers first.
6. Release one finished module at a time.
7. Global from the start: many languages, currencies, time zones and tax systems.

## How a module is built

Old rules, then flow, then technical design, then wireframe, then the user's approval, then
build, test, review and security check. The user hands over modules one at a time; do not
start porting one that has not been asked for.

## Module inventory

A draft grouping of what exists today. The user decides what is kept, merged or dropped.

| Platform area | Legacy CodeIgniter | creativlab modules |
| :--- | :--- | :--- |
| Account and access | Auth, Login, GoogleLogin, ForgotPassword, Users (KYC) | User |
| Clients and projects | Admin, Dashboard | Subscription (client projects), Project, Task, Team |
| Billing and payments | PaymentController, StorePayment | Subscription, PaymentGateway, Coupon, Currency |
| Store | Store | Ecommerce, Category, Brand, Wishlist, Listing |
| SEO service | SeoServices, Cron | SeoSetting |
| Support and messaging | Contact, SmsExample | SupportTicket, ContactMessage, Newsletter, EmailSetting |
| Content | Blog, Testimonials, Search | Blog, Page, Menu, FAQ, Testimonial, Partner |
| Page builder | | Webinar |
| HR | | Attendance, Payroll |
| Settings | Migrate | GlobalSetting, Language, Country, State, City |

## Decisions

- Icons: Hugeicons stroke-rounded. Brand colour: Arknox orange.
- UI: Tailwind with shadcn/ui; the panel uses coss ui components (2026-12-12).
- Wireframes are text drawings; the look is judged on the real screen (2026-12-12).
- Languages: English, Hindi and Arabic ship first (2026-12-12), with Paraglide JS.
- First module to finish: Sales quotations, from lead to quotation to project to payment
  (2026-12-19). The sample PDF was approved the same day and quotations are built.
- Payments: India first. An international gateway is a later, separate decision (2026-12-19).
- Hindi and Arabic text gets a check by a native reader before launch (2026-12-19).
- Migration cutoff from the old system: the first day of the month after launch (2026-12-19).
- Tax rules are not settled (2026-12-19): GST and tax outside India wait for the user's CA.
  Treat every tax rule in the specs as a proposal until the user confirms it.
- Merging into `main` is the user's call, after their own browser check (2026-12-19).

## Open

- Mails to staff are English only; mails to clients go out in English, Hindi or Arabic.
- Tax: GST and tax outside India, pending the user's CA.
- International payment gateway (India first; see Decisions).
- The panel screens need an approved text wireframe before the rebuild. New screens' text
  wireframes are shown to the user and approved one by one.
