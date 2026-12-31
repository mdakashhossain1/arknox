# Arknox compliance baseline

Research for the owner. Not legal advice. Read on 2026-12-24.

How to read the tables:

- **R** = the official page or its text came back in a search extract today. The wording was not read in full on the page itself, so check the exact text before you quote it.
- **U** = Unverified. Not confirmed from an official source today. It comes from general background knowledge. Do not rely on it until it is checked.
- Where the table says "Read" in the date column, the date is 2026-12-24.

---

## A. One-page brief

**Goal:** one set of practices that satisfies India, EU/EEA, UK and as much of the rest as possible. When two laws differ, follow the stricter one for everyone.

### What we must do

1. Collect only the personal data we need. Say why, at the point of collection. Keep a record of every consent (who, what text, which version, when, from where).
2. Give every user "download my data", "correct my data", "delete my data" and "withdraw consent" in the panel. Answer within one month (EU/UK). Keep it under that for India too.
3. Publish a privacy notice, a grievance contact (name, email, 48-hour acknowledgement, one-month answer), company identity and postal address.
4. Keep a written breach runbook. Clocks: India CERT-In 6 hours, EU/UK regulator 72 hours, India DPDP Board 72 hours (from 13 May 2027), affected users without delay.
5. Sign a data processing agreement with every vendor that touches personal data (email, SMS, KYC, hosting, Razorpay, analytics).
6. For EU/UK customers, put the withdrawal and digital-content waiver step in the checkout: express consent, acknowledgement of lost withdrawal right, and an emailed confirmation.
7. Record the click-accept of terms: user, time in UTC, IP, terms version, text hash, what was bought. This is also our evidence in a dispute or chargeback.
8. Issue a proper tax invoice for every sale. Keep invoices, credit notes and payment records for the longest period in the retention table (at least 8 years is the safe default).
9. Register where the law makes us: GST/LUT in India, EU VAT through the non-Union One Stop Shop for consumer sales, UK VAT for consumer sales. Check US sales tax nexus by state.
10. Screen customers and countries against sanctions lists before we take an order or deliver code.
11. Keep security logs for 180 days inside India (CERT-In) and processing logs for at least 1 year (DPDP Rules).
12. Make the public site and panel accessible (WCAG 2.1 AA as the target). EU rules for online shops apply since 28 June 2025.

### What we must show

- Seller name, address, email, phone, company number and tax IDs on every public page footer or an Imprint page (Germany and Austria need a full imprint).
- Terms, privacy notice, cookie notice, and one plain "Refunds and credit" page. The no-refund rule must be visible before payment and accepted by a click.
- Price with tax shown, currency, and what happens to unused prepaid money.
- The 3-month free support rule and what is paid after it.
- Grievance officer details.
- Equal-weight "Accept" and "Reject" buttons in the cookie banner, shown only if we use non-essential cookies.

### What we must not do

- Do not promise "no refunds under any law". Say: no refunds for change of mind. Unused paid money becomes credit. Legal rights that cannot be waived stay. A clause that claims otherwise is not enforceable and can cause chargebacks and regulator action.
- Do not store the full Aadhaar number. Keep only the provider's reference key, the last 4 digits, the result and the time. Do not store Aadhaar photocopies unmasked.
- Do not run Aadhaar checks outside an approved route (UIDAI-approved KUA/sub-KUA or an offline method). Do not force Aadhaar from anyone.
- Do not set analytics or marketing cookies before consent in EU/UK.
- Do not send marketing email or SMS without consent (India, EU, UK) or without opt-out and postal address (US).
- Do not collect data from children. Set the minimum age to 18 for buying.
- Do not keep ID documents and selfies longer than the dispute period. Delete on a schedule.
- Do not send EU/UK personal data to a vendor without a transfer tool (adequacy, SCCs or equivalent).
- Do not sell or deliver to sanctioned people, places or banned end uses.
- Do not use the real database `id` in any link, form or email. (Project rule, also good privacy practice.)

### Biggest open points (details in section C)

- The prepaid balance may be regulated as prepaid payment or e-money. Unverified.
- Exactly how our Aadhaar provider is approved (KUA or sub-KUA) and what its contract lets us keep. Unverified.
- Whether we must name an EU and a UK representative. Likely yes if we offer to people there. Unverified in detail.

---

## B. Requirements by area

### B1. Data protection: India

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| DPDP Rules notified 13 Nov 2025 (one PIB document says 14 Nov). Board rules and definitions apply from notification. Consent-manager rule (Rule 4) one year later (about Nov 2026). Rules 3, 5-16, 22, 23 apply 18 months after publication (about 13 May 2027). | DPDP Rules 2025, gazette 7596 GI/2025 | https://www.meity.gov.in/static/uploads/2025/11/53450e6e5dc0bfa85ebd78686cadad39.pdf ; PIB explainer https://static.pib.gov.in/WriteReadData/specificdocs/documents/2025/nov/doc20251117695301.pdf | R (dates from search extract; check the gazette for the exact day) |
| Breach: tell each affected person without delay; send the Board a detailed report within 72 hours of becoming aware (longer only if the Board allows). | DPDP Rules 2025, Rule 7 | same gazette | R |
| Keep processing logs and related personal data for at least 1 year, unless another law says otherwise. Security safeguards (encryption, access control, logs) are in Rule 6. | DPDP Rules 2025, Rules 6 and 8(3) | same gazette | R (rule numbers differ between summaries; confirm) |
| Erasure when purpose ends: warn the person at least 48 hours before deleting, per the Third Schedule classes. | DPDP Rules 2025, Rule 8 | same gazette | R |
| Child (under 18): verifiable parent consent before processing; no tracking or targeted ads to children (Act). | DPDP Act 2023 s.9; Rules, Rule 10 | same gazette | R for Rule 10; U for the Act section number |
| Notice before or with consent request, in plain language, itemised; consent must be free, specific, informed, withdrawal as easy as giving. | DPDP Act 2023 ss.5-6 | https://www.meity.gov.in/data-protection-framework | U |
| Rights: access, correction, erasure, grievance redress, nominate someone. | DPDP Act 2023 ss.11-14 | same | U |
| Publish contact of the person who answers questions; run a grievance process before the Board. | DPDP Act 2023 s.8(10), s.13 | same | U |
| Cross-border transfer allowed except to countries the government restricts by notice. | DPDP Act 2023 s.16 | same | U |
| Penalties (very high for security failure and for failing to notify a breach). Exact amounts. | DPDP Act 2023, Schedule | same | U |
| Old regime: IT Act s.43A and SPDI Rules 2011 (reasonable security, privacy policy, grievance officer, consent for sensitive data). To be replaced when DPDP is fully in force. | IT Act 2000 s.43A; SPDI Rules 2011 | https://www.meity.gov.in/ | U |
| CERT-In: report listed cyber incidents within 6 hours of noticing; keep ICT logs 180 days inside India; applies to body corporates and service providers. | CERT-In Directions No. 20(3)/2022, 28 Apr 2022 under IT Act s.70B(6) | https://www.cert-in.org.in/PDF/CERT-In_Directions_70B_28.04.2022.pdf ; FAQ https://www.cert-in.org.in/PDF/FAQs_on_CyberSecurityDirections_May2022.pdf | R |

Plain reading: until about 13 May 2027 the SPDI Rules and IT Act are the live Indian rules. After that DPDP applies in full. Build to DPDP now. (U on whether SPDI is repealed on that date.)

### B2. Data protection: EU/EEA

| Requirement | Law and article | Official source | Status |
| :--- | :--- | :--- | :--- |
| GDPR applies to us when we offer goods or services to people in the EU, even from India. | GDPR Art 3(2) | https://eur-lex.europa.eu/eli/reg/2016/679/oj | U |
| Need a lawful basis for each purpose. Contract (orders, delivery), legal obligation (tax records), legitimate interests (fraud, disputes, security), consent (marketing, non-essential cookies). | GDPR Art 6 | same | U |
| Consent: freely given, specific, informed, unambiguous, as easy to withdraw; no bundled consent; no cookie walls as a default. | GDPR Art 4(11), 7; EDPB Guidelines 05/2020 | https://www.edpb.europa.eu/our-work-tools/our-documents/guidelines/guidelines-052020-consent-under-regulation-2016679_en | R (guideline exists and covers these points) |
| Privacy notice contents: who we are, purposes, bases, recipients, transfers, retention, rights, complaint right. | GDPR Art 13-14 | EUR-Lex link above | U |
| Rights requests: answer in one month; extend by two months if complex; free of charge normally. | GDPR Art 12(3), 15-22 | EUR-Lex link above | U for EU text; R for the same one-month rule in the UK ICO guide (see B3) |
| Breach: tell the supervisory authority within 72 hours unless unlikely to risk people; tell people without delay if high risk; keep a breach record. | GDPR Art 33-34 | EUR-Lex link above | U |
| Transfers out of the EU need adequacy, or SCCs, or another Art 46 tool. India has no EU adequacy decision (to confirm on the list). US companies on the Data Privacy Framework are covered by adequacy (decision of 10 Jul 2023). | GDPR Ch V Art 44-49; Decision 2023/1795; SCCs Decision 2021/914 | https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/adequacy-decisions_en ; https://eur-lex.europa.eu/eli/dec_impl/2023/1795/oj/eng | R for DPF; U for "India has none" and for SCC decision number |
| Direct collection from a person in the EU into our own systems may not count as a "transfer". Our EU/US processors sending data to India does. Check with a lawyer. | EDPB Guidelines 05/2021 on Art 3 and Ch V | https://www.edpb.europa.eu/ | U |
| Representative in the EU if we are outside the EU and Art 3(2) applies (limited exemption for occasional, small-risk processing). | GDPR Art 27 | EUR-Lex link above | U |
| Written data processing agreement with each processor; check sub-processors. | GDPR Art 28 | EUR-Lex link above | U |
| Records of processing (small firms are exempt only if processing is occasional and low risk; assume we need it). | GDPR Art 30 | EUR-Lex link above | U |
| Privacy by design, security measures, DPIA for high risk (face matching and ID documents at scale may need one). | GDPR Art 25, 32, 35 | EUR-Lex link above | U |
| Face comparison used to identify a person is biometric data. That is special category data and needs a narrow basis (explicit consent, or establishment of legal claims). Document the choice. | GDPR Art 9, Recital 51 | EUR-Lex link above | U |
| DPO needed only for large-scale monitoring or large-scale special category data. Probably not now. | GDPR Art 37 | EUR-Lex link above | U |
| Fines up to EUR 20m or 4% of turnover. | GDPR Art 83 | EUR-Lex link above | U |

### B3. Data protection: UK

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| UK GDPR plus Data Protection Act 2018 mirror the EU rules. UK representative if we are outside the UK. | UK GDPR Art 3(2), 27 | https://ico.org.uk/ | U |
| Subject access: one calendar month; clock starts after ID is confirmed; up to two more months if complex; can pause to ask for clarification. Under review after the 2025 Act. | UK GDPR Art 12, 15 | https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/subject-access-requests/a-guide-to-subject-access/ | R |
| Data (Use and Access) Act 2025 changed cookie rules: new exceptions (for example, statistics to improve the service). Advertising still needs consent. ICO commencement statement February 2026. PECR fines up to GBP 17.5m or 4% of turnover. | DUAA 2025; PECR schedule | https://ico.org.uk/about-the-ico/media-centre/news-and-blogs/2026/02/statement-on-the-commencement-of-the-data-use-and-access-act-duaa ; https://ico.org.uk/for-organisations/direct-marketing-and-privacy-and-electronic-communications/guidance-on-the-use-of-storage-and-access-technologies/what-are-the-exceptions/ | R |
| Transfers from the UK: UK adequacy regulations, IDTA or the UK Addendum to SCCs. | UK GDPR Art 44-46 | https://ico.org.uk/ | U |
| Breach: report to the ICO within 72 hours. | UK GDPR Art 33 | https://ico.org.uk/ | U |

### B4. Data protection: US and other countries

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| California: applies to a for-profit business in California that meets one test: revenue above a CPI-adjusted threshold (USD 26,625,000 for 2025-2026), 100,000 consumers or households, or 50% of revenue from selling or sharing data. Opt-out of sale or sharing, including by Global Privacy Control. | CCPA/CPRA, Civ. Code 1798.140(d) | https://cppa.ca.gov/regulations/cpi_adjustment.html ; https://www.oag.ca.gov/privacy/ccpa | R |
| Other US states with comprehensive laws (IAPP list): CA, CO, CT, DE, IN, IA, KY, MD, MN, MT, NE, NH, NJ, OR, RI, TN, TX, UT, VA. Thresholds vary (often 100,000 residents, or 25,000 with data sales). Small volume of US consumers likely keeps us below. Recheck yearly. | State statutes | https://iapp.org/resources/article/us-state-privacy-laws-overview | R (list); U (each threshold) |
| US children: COPPA, under 13. | 16 CFR Part 312 | https://www.ftc.gov/ | U |
| UAE: Federal Decree-Law 45/2021 (PDPL). | UAE PDPL | https://u.ae/ | U |
| Saudi Arabia: Personal Data Protection Law (in force 2023; enforcement from 2024). | Saudi PDPL | https://sdaia.gov.sa/ | U |
| Singapore: PDPA 2012; notify the PDPC of a significant breach within 3 calendar days. | PDPA 2012 | https://www.pdpc.gov.sg/ | U |
| Canada: PIPEDA (consent, accountability, breach record, report real risk of significant harm). | PIPEDA | https://www.priv.gc.ca/ | U |
| Australia: Privacy Act 1988, Australian Privacy Principles; small business (turnover under AUD 3m) is mostly exempt. | Privacy Act 1988 | https://www.oaic.gov.au/ | U |
| Brazil: LGPD, Law 13.709/2018; lawful bases like GDPR; regulator ANPD. | LGPD | https://www.gov.br/anpd/ | U |

### B5. Aadhaar

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| Section 57 (use of Aadhaar by any body corporate or person to prove identity) was read down by the Supreme Court on 26 Sep 2018 and omitted by the 2019 amendment. Private firms cannot insist on Aadhaar. They may ask for it only voluntarily and only where a law allows. | Aadhaar Act 2016 s.57; Puttaswamy (Aadhaar), 2018; Aadhaar and Other Laws (Amendment) Act 2019 | https://uidai.gov.in/images/news/Judgement_26-Sep-2018.pdf ; https://uidai.gov.in/images/news/Amendment_Act_2019.pdf ; https://indiacode.nic.in/show-data?actid=AC_CEN_37_85_00001_201618_1517807328460&orderno=67&sectionId=3635&sectionno=57 | R |
| Who may run Aadhaar authentication: a "requesting entity" approved by UIDAI. AUA uses Yes/No authentication. KUA is an AUA that also gets e-KYC (name, address, photo). Sub-AUA/sub-KUA reaches the service through an AUA/KUA; the AUA/KUA needs UIDAI approval and a joint undertaking, both are jointly and severally liable, annual audit applies. | Aadhaar (Authentication and Offline Verification) Regulations 2021, as amended 2025 (reg 14(1)(ga)) | https://uidai.gov.in/images/The_Aadhaar_Authentication_and_Offline_Verifications_Regulations_2021-_Clean_copy-30122025.pdf ; https://uidai.gov.in/images/Circular_2_of_2025_Amended__Sub-AUA_and_Sub-KUA_application_form__Joint_Undertaking.pdf | R (definitions); U (what the 2025 amendment changed) |
| Meaning for Arknox: a software seller is not a KUA. Take Aadhaar OTP e-KYC only through a provider that is a UIDAI-approved KUA, and confirm in writing whether Arknox must be registered as its sub-KUA. | same | same | U (conclusion; confirm with the provider and UIDAI) |
| Masking: when you hold a photocopy or image, mask the first 8 digits; keep only the last 4. UIDAI offers "Masked Aadhaar". | UIDAI guidance, Aadhaar Act s.29 and Sharing of Information Regulations 2016 | https://www.uidai.gov.in/283-faqs/aadhaar-online-services/e-aadhaar/1887-what-is-masked-aadhaar.html ; https://www.uidai.gov.in/images/The_Aadhaar_Sharing_of_information_regulation_2016.pdf | R for the masking rule as reported; U for the exact legal source |
| Storing the full 12-digit number: entities that are allowed to hold it must keep it in an Aadhaar Data Vault (encrypted), use a reference key or token elsewhere, and not display it. UIDAI FAQs (Nov 2025) and a July 2025 circular. A law firm note says the vault duty applies to "requesting entities", not to other entities that only hold copies for internal reasons. | UIDAI Aadhaar Data Vault circular 18 Jul 2025; Reference Key circular | https://www.uidai.gov.in/images/FAQs_Aadhaar_Data_Vault_03112025_v10.pdf ; https://www.uidai.gov.in/images/54Circular_for_Reference_Key.pdf | U (FAQ PDF could not be read in this session; only a law-firm summary was read) |
| **Answer: can a private software company store the full number?** Not as a rule. The Act allows it only for an approved requesting entity and only for the purpose and with the vault controls UIDAI sets. No official text read today gives a private non-KUA company a right to keep it. Safe choice for Arknox: do not store it. Keep the provider's reference/transaction ID, last 4 digits, name match result, time, consent record. | synthesis | n/a | U (conclusion, because the primary UIDAI text was not read in full) |
| Aadhaar authentication logs must be deleted after 6 months (reported from the 2018 judgment). | Puttaswamy (Aadhaar) 2018 | judgment link above | U |
| Consent and purpose: voluntary, informed consent at each authentication; say exactly what is taken. | Aadhaar Act s.8; 2021 Regulations | UIDAI links above | U |
| Penalties for unlawful use, disclosure or storage: offences and fines in Chapter VII of the Act. | Aadhaar Act ss.37-42 | https://uidai.gov.in/hi/aadhaar-act | U (amounts not read) |
| UIDAI reportedly plans to require private entities that ask for Aadhaar (for example hotels) to register first. Status unclear. | news reports, Dec 2025 | https://www.deccanherald.com/ (search result) | U (news only) |

### B6. Consumer law and the no-refund rule

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| EU consumers: 14-day right to withdraw from distance contracts. Cannot be waived by contract terms. | Consumer Rights Directive 2011/83/EU Art 9, 25 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32011L0083 | U for Art 9 and 25 numbers |
| Digital content not on a physical medium (download of code, store products): right is lost once delivery starts if the consumer gave prior express consent, acknowledged the loss of the right, and the trader sent confirmation of the contract. Read strictly (CJEU PE Digital C-641/19). | CRD Art 16(m), with Art 7(2), 8(7) | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:02011L0083-20180701 ; https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX%3A62019CJ0641 | R |
| Digital service or service contract (custom project work): the consumer must have asked for performance to start within the withdrawal period. For a fully performed service the right is lost only with express consent and acknowledgement. If we fail the steps, the consumer may withdraw and need not pay for what was used. | CRD Art 7(3), 8(8), 14(3)-(4), 16(a) | CRD links above | R for Art 7(3), 8(8), 14(4)(b) as read in search extract; U for Art 16(a) wording |
| A CJEU case (Sky Osterreich, C-234/25, July 2026) addresses whether a streaming subscription is digital content or a digital service under Art 16(m). Holding not read. | CJEU C-234/25 | https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX%3A62025CJ0234 | U (holding) |
| "Made to the consumer's specification" exception applies to goods; whether it helps custom software is unclear. | CRD Art 16(c) | CRD link | U |
| EU digital-content conformity remedies (repair, price reduction, termination) cannot be excluded for consumers. | Digital Content Directive (EU) 2019/770 | https://eur-lex.europa.eu/eli/dir/2019/770/oj | U |
| B2B: withdrawal and these remedies do not apply to businesses. Mark the buyer type at checkout and keep the VAT ID. A person buying for a business but without a VAT ID is treated as a consumer in many member states. | CRD scope; national law | n/a | U |
| Unfair terms: a term that causes a significant imbalance against a consumer is not binding. The Directive's list includes terms that keep prepayments with no compensation when the trader cancels, and limits on legal rights. | Unfair Contract Terms Directive 93/13/EEC Art 3, Annex | https://eur-lex.europa.eu/eli/dir/1993/13/oj | U |
| UK: cancellation right and the digital content waiver work the same way. Digital content cannot start in the cancel period without express consent and acknowledgement. If not, the consumer pays nothing for that supply (reg 37(4)). | Consumer Contracts (Information, Cancellation and Additional Charges) Regulations 2013 SI 2013/3134, reg 37 | https://www.legislation.gov.uk/uksi/2013/3134/regulation/37 | R |
| UK: for faulty digital content the remedies are repair or replacement, then price reduction. Full refund where the trader had no right to supply. Cannot be excluded for consumers. | Consumer Rights Act 2015 ss.43-46 | https://www.legislation.gov.uk/ukpga/2015/15/pdfs/ukpga_20150015_en.pdf | R |
| UK unfair terms guidance (CMA / DBT). | Consumer Rights Act 2015 Part 2 | https://assets.publishing.service.gov.uk/media/6a609329b00f3323bf1a23f3/unfair_contract_terms_guidance.pdf | R (document exists; content not read) |
| India: Consumer Protection Act 2019 gives a right to redress for defect or deficiency in service, unfair trade practice and unfair contract (a contract term causing significant change in rights to the consumer's detriment). A "no refunds" term cannot remove that. | CPA 2019, ss.2(11), 2(46), 2(47) | https://www.indiacode.nic.in/ | U (section numbers and wording) |
| India E-Commerce Rules 2020: appoint a grievance officer and show name, contact and designation on the platform. Acknowledge within 48 hours; resolve within one month. Show seller details and refund/exchange terms. No unfair trade practice. A 2026 amendment is reported to start 1 Jan 2027. | Consumer Protection (E-Commerce) Rules 2020; PIB release PRID 2308759 | https://www.pib.gov.in/PressReleasePage.aspx?PRID=2308759&reg=48&lang=2 | R for the grievance times as reported; U for the 2027 amendment details |
| **What a no-refund clause cannot override** (summary): EU/UK mandatory withdrawal and conformity rights for consumers unless the steps above are done; non-conformity remedies; fraud or non-delivery; unfair-term control; India deficiency-in-service and unfair-contract remedies; card-network and payment-law rights. | synthesis | n/a | U (conclusion; each part is sourced above) |
| Our design that stays inside the law: no cash refunds for change of mind; unused paid money becomes credit; for EU/UK consumers show and record the waiver steps; if a defect is not fixed, offer the legal remedy. Whether credit instead of cash satisfies a consumer's legal right to reimbursement is not settled in the sources read. | synthesis | n/a | U |
| Card networks: Visa treats a no-refund policy as valid only if clearly disclosed before purchase, with a click-to-accept or an acknowledgement near the pay button, and says it never limits legal rights. Mastercard: no disclosed policy means the merchant must accept returns and credit. | Visa Merchant Dispute Management Guide; Mastercard Chargeback Guide | https://usa.visa.com/dam/VCOM/global/support-legal/documents/merchants-dispute-management-guidelines.pdf ; https://www.mastercard.us/content/dam/public/mastercardcom/na/global-site/documents/chargeback-guide.pdf | R (as reported; guides may be older than current rules) |
| Razorpay: merchants must show the refund policy with timelines on the site and disclose it at purchase; give documents to answer a chargeback fast; for digital goods, logs showing access or download are accepted evidence. | Razorpay Terms; Razorpay disputes docs | https://razorpay.com/terms/ ; https://razorpay.com/docs/payments/disputes/?preferred-country=IN | R |
| Prepaid client balance: may fall under India RBI prepaid payment instrument rules or EU/UK e-money rules unless it is only credit for our own goods and services. | RBI PPI Master Directions; EU E-Money Directive 2009/110/EC | https://www.rbi.org.in/ | U (not researched; see section C) |

### B7. Electronic contracts and evidence

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| Contracts made by electronic means are valid. | IT Act 2000 s.10A | https://www.indiacode.nic.in/ | U |
| Electronic records are admissible with a certificate. The Bharatiya Sakshya Adhiniyam 2023 (in force 1 Jul 2024) replaced Evidence Act s.65B with s.63 and a certificate in a Schedule, signed by the party and by an expert. Keep hash values of exported logs. | BSA 2023 s.63 and Schedule | https://www.indiacode.nic.in/ | U |
| EU: an electronic signature cannot be denied legal effect only because it is electronic. A simple click-accept is enough for most contracts. | eIDAS Regulation (EU) 910/2014 Art 25 | https://eur-lex.europa.eu/eli/reg/2014/910/oj | U |
| Record per click-accept: user pid, organisation pid, email, UTC time, IP address, user agent, document type and version, SHA-256 of the exact text shown, language, the order or quote pid and amount, the consent boxes ticked (withdrawal waiver, terms, privacy), and the confirmation email sent. Add the OTP or code used where the quotation flow uses one. | design, supports the rules above and the Visa/Razorpay evidence rules | n/a | U (our design choice, not a legal minimum) |

### B8. Tax

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| India: export of services to a customer outside India is zero-rated if the five conditions are met: supplier in India, recipient outside India, place of supply outside India, payment in convertible foreign exchange (or INR where RBI allows), supplier and recipient not merely establishments of one person. Export can be made without paying IGST under a Letter of Undertaking (LUT), or with IGST and a refund. | IGST Act 2017 s.2(6), s.16 | https://cbic-gst.gov.in/aces/Documents/IGST-bill.pdf ; https://cbic-gst.gov.in/pdf/Final_Master_circular_LUT_Bond_04102017.pdf | R |
| LUT is filed online each financial year. Rule number and form. | CGST Rules r.96A | https://www.cbic-gst.gov.in/ | U |
| Advance for services: time of supply is the earlier of invoice date or payment date, so tax can fall due on receipt of an advance. Check how it applies to staged and prepaid payments, and to credit that is never used. | CGST Act s.13 | https://www.cbic-gst.gov.in/ | U |
| Credit notes: a supplier can issue one for a reduction in value, with time limits. A "refund as credit" still needs the correct tax document. | CGST Act s.34 | https://www.cbic-gst.gov.in/ | U |
| Invoice contents (name, address, GSTIN, number, date, HSN/SAC, value, tax, place of supply, state, signature) and issue within 30 days for services. E-invoicing needs a turnover threshold; check the current figure. | CGST Act s.31; CGST Rules r.46-47 | https://www.cbic-gst.gov.in/ | U |
| Domestic B2B/B2C: CGST+SGST or IGST by place of supply. | CGST/IGST Acts | https://www.cbic-gst.gov.in/ | U |
| EU: a non-EU seller of electronic services to EU consumers (B2C) can register in one EU member state under the non-Union OSS scheme and file one return. No threshold for non-EU sellers (the EUR 10,000 threshold is only for EU-established sellers). | VAT Directive 2006/112/EC Title XII ch.6; Implementing Reg 282/2011 | https://vat-one-stop-shop.ec.europa.eu/one-stop-shop_en ; https://vat-one-stop-shop.ec.europa.eu/one-stop-shop/register-oss_en | R |
| EU B2B: services to a business with a valid VAT ID are taxed in the customer's country and the customer accounts for it (reverse charge). Verify the VAT ID in VIES and keep proof. The searches did not return this rule. | VAT Directive Art 44, 196 | https://eur-lex.europa.eu/eli/dir/2006/112/oj | U |
| EU: keep two non-conflicting proofs of customer location (billing address, IP, card country). | Implementing Reg 282/2011 Art 24b | EUR-Lex | U |
| UK: overseas sellers of digital services to UK consumers register for UK VAT; no threshold. B2B reverse charge. | VAT Act 1994; HMRC guidance | https://www.gov.uk/guidance/vat-and-overseas-goods-sales-and-services | U |
| US: sales tax depends on the state. Remote sellers can have nexus above state sales or transaction thresholds (post-Wayfair). Taxability of downloaded software and SaaS differs by state. Check only if US volume grows. | state laws; South Dakota v. Wayfair (2018) | https://www.streamlinedsalestax.org/ | U |

### B9. Marketing: email, SMS, WhatsApp

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| US email: accurate sender and routing information, no misleading subject, mark as ad (not necessarily in the subject), valid postal address, clear opt-out, honour opt-out within 10 business days, opt-out works 30 days, no fee, no selling opted-out addresses. Applies to B2B email too. Responsibility cannot be handed to a vendor. | CAN-SPAM Act; 16 CFR Part 316 | https://www.ftc.gov/business-guidance/resources/can-spam-act-compliance-guide-business | R |
| EU/UK email: consent for marketing to individuals, except existing customers for similar products with a clear opt-out at each message ("soft opt-in"). Right to object to marketing at any time. | ePrivacy Directive 2002/58/EC Art 13; GDPR Art 21(2); UK PECR reg 22 | https://eur-lex.europa.eu/eli/dir/2002/58/oj | U |
| India email and SMS under DPDP: consent for marketing use, with notice; easy withdrawal. | DPDP Act ss.5-6 | https://www.meity.gov.in/data-protection-framework | U |
| India SMS: sender (entity) registration, registered header (up to 11 characters, now with a message-type suffix: -P promotional, -S service, -T transactional, -G government), registered content templates, consent and preference records held in the telecom operator DLT ledgers. Unused templates are deactivated after 90 days (from the 2025 amendment document; confirm final wording). | TRAI Telecom Commercial Communications Customer Preference Regulations 2018 and 2025 amendment | https://www.trai.gov.in/sites/default/files/2024-09/RegulationUcc19072018.pdf ; https://www.trai.gov.in/sites/default/files/2025-02/Regulation_12022025.pdf ; https://trai.gov.in/advice-to-senders | R |
| WhatsApp Business: opt-in required, approved templates for first contact, policy enforcement. The searches did not return the policy text. | WhatsApp Business Messaging Policy | https://business.whatsapp.com/policy | U |
| Transactional email (receipts, security codes, delivery) is allowed without marketing consent. Keep it free of promotion. Keep marketing and transactional streams separate. | general rule across the above | n/a | U |

### B10. Cookies and tracking

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| EU: storing or reading information on a device needs consent, except strictly necessary for a service the user asked for (login, cart, security, load balancing, stored consent choice). Analytics, advertising and social widgets need consent in most member states. | ePrivacy Directive Art 5(3); Germany TDDDG s.25 | https://eur-lex.europa.eu/eli/dir/2002/58/oj ; https://www.gesetze-im-internet.de/ttdsg/ | U |
| Consent must meet the GDPR standard: clear action, equal Accept and Reject, no pre-ticked boxes, no consent from scrolling, record kept, easy to withdraw. | GDPR Art 4(11), 7; EDPB Guidelines 05/2020 | https://www.edpb.europa.eu/our-work-tools/our-documents/guidelines/guidelines-052020-consent-under-regulation-2016679_en | R |
| UK: the 2025 Act adds an exception for statistics used to improve the service; advertising still needs consent. | DUAA 2025, PECR | https://ico.org.uk/for-organisations/direct-marketing-and-privacy-and-electronic-communications/guidance-on-the-use-of-storage-and-access-technologies/what-are-the-exceptions/ | R |
| US: California requires honouring Global Privacy Control as an opt-out of sale or sharing. | CCPA | https://www.oag.ca.gov/privacy/ccpa | R |
| Simplest safe design: use only essential cookies on the panel and the site, and no third-party trackers. Then no banner is needed in the EU, only a cookie notice. If we add analytics, use a cookie-free tool or ask for consent. | design | n/a | U (conclusion; see Art 5(3) row) |

### B11. Accessibility

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| European Accessibility Act: e-commerce services to consumers in the EU must be accessible from 28 June 2025. Microenterprises that provide services are exempt (fewer than 10 staff and turnover or balance sheet up to EUR 2m; check the exact "and/or" in Art 3). National laws add details. | Directive (EU) 2019/882 Art 32, Art 3 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX%3A32019L0882 ; https://europa.eu/youreurope/business/selling-in-eu/selling-goods-services/accessibility/index_en.htm | R |
| Technical yardstick: WCAG 2.1 AA via the harmonised standard EN 301 549. | EN 301 549 | https://www.etsi.org/ | U |
| Right-to-left, keyboard use, contrast, labels and error text are part of AA. Our logical-property rule helps. | WCAG 2.1 | https://www.w3.org/TR/WCAG21/ | U |
| Indian law: Rights of Persons with Disabilities Act 2016 s.46; GIGW is for government. | RPwD Act | https://www.indiacode.nic.in/ | U |

### B12. Required public pages and notices

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| Germany: easy to find, always available imprint: name, address, legal form, authorised representatives, email and a second quick contact route, commercial register entry, VAT ID. | DDG s.5 | https://www.gesetze-im-internet.de/ddg/__5.html | R |
| Austria: similar duty under the E-Commerce-Gesetz s.5. | ECG s.5; Directive 2000/31/EC Art 5 | https://www.ris.bka.gv.at/ | U |
| EU consumer pre-contract information: seller identity, price with tax, main features, how to pay, delivery, withdrawal right or why not, complaint handling, digital content compatibility. | CRD Art 6 | CRD link | U |
| India: e-commerce entity shows legal name, address, contact, grievance officer details; seller details and refund terms. | E-Commerce Rules 2020 | PIB link in B6 | R (grievance part); U (rest) |
| India: SPDI Rules require a published privacy policy and a grievance officer; DPDP requires a published contact for privacy questions. | SPDI Rules r.4-5; DPDP s.8(10) | https://www.meity.gov.in/ | U |
| Privacy notice must include: who we are, data and purposes, lawful bases, recipients and processors, transfers and tools, retention, rights, how to complain, withdrawal of consent. | GDPR Art 13-14 | EUR-Lex | U |
| Pages to ship: Terms of service, Privacy notice, Cookie notice, Refunds and credit, Support policy (3 months free), Imprint/Company details, Grievance officer, Acceptable use, Sub-processor list, Security contact. Legal text is not machine-translated; English is authoritative (project rule). | design, from rows above | n/a | U |
| DPO: not needed now. Name a privacy contact instead. | GDPR Art 37 | EUR-Lex | U |

### B13. Security and breach duties

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| India CERT-In: report within 6 hours; logs for a rolling 180 days inside India; incident email incident@cert-in.org.in. Partial information is allowed first. | CERT-In Directions 2022 | https://www.cert-in.org.in/PDF/CERT-In_Directions_70B_28.04.2022.pdf | R |
| India DPDP: report to the Board within 72 hours; tell affected people without delay; reasonable security safeguards; 1-year logs. | DPDP Rules 2025 r.6-7 | gazette link in B1 | R |
| EU/UK: authority 72 hours; individuals if high risk. | GDPR Art 33-34 | EUR-Lex | U |
| Payments: Razorpay holds card data; we never see or store card numbers (keeps us out of full PCI scope). | PCI DSS (SAQ A style) | https://www.pcisecuritystandards.org/ | U |
| Runbook: detect, contain, log time of awareness, decide who to notify (CERT-In, Board, EU/UK authority, users, Razorpay, KYC provider), preserve evidence, write the record. | design | n/a | U |

### B14. Retention periods

| Record | Common requirement | Official source | Status |
| :--- | :--- | :--- | :--- |
| India GST invoices, returns, accounts | 72 months from the due date of the annual return (check) | https://www.cbic-gst.gov.in/ (CGST Act s.36) | U |
| India company books | 8 years (Companies Act s.128) | https://www.mca.gov.in/ | U |
| Germany commercial and tax records | 8 to 10 years; invoices 8 years after recent changes | https://www.gesetze-im-internet.de/ | U |
| UK VAT records | 6 years | https://www.gov.uk/ | U |
| EU VAT OSS records | 10 years | https://vat-one-stop-shop.ec.europa.eu/ | U |
| Security and ICT logs | 180 days inside India (CERT-In) | CERT-In link | R |
| DPDP processing logs and related personal data | at least 1 year | gazette link | R |
| Aadhaar authentication logs | 6 months | judgment link | U |
| Click-accept and consent records | the contract limit period plus margin (India: 3 years for most claims, check) | https://www.indiacode.nic.in/ (Limitation Act) | U |
| KYC documents and selfie | no fixed law found; keep only for the dispute window we choose in the spec, then delete (data minimisation) | GDPR Art 5(1)(c),(e); DPDP erasure rule | U |
| Suggested default: financial records 8 years; contract and consent records 7 years; logs 1 year (security logs 180 days minimum in India); KYC images 90 days after the last open project or dispute closes; delete personal data when erasure is asked unless a record duty applies. | design | n/a | U |

### B15. Children

| Region | Minimum age or rule | Official source | Status |
| :--- | :--- | :--- | :--- |
| India | Under 18 is a child under DPDP; verifiable parent consent; no tracking or targeted ads. A minor cannot make a valid contract (Contract Act s.11). | gazette link; https://www.indiacode.nic.in/ | R for DPDP Rule 10; U for the rest |
| EU | Consent age for online services is 16, member states may lower to 13. | GDPR Art 8 | U |
| UK | 13 | DPA 2018 s.9 | U |
| US | COPPA, under 13 | 16 CFR Part 312 | U |
| Our rule | Sell only to people 18 or older; ask for date of birth or a declaration at sign-up; refuse and delete if under 18. | design | U |

### B16. Export controls and sanctions

| Requirement | Law and section | Official source | Status |
| :--- | :--- | :--- | :--- |
| EU: bans on IT consultancy and certain software (enterprise management, industrial design, banking software) for Russian government and Russian-established recipients, including updates. Circumvention through third-country affiliates is caught. | Council Regulation (EU) 833/2014 Art 5n and 5n(2b), Annex XXXIX | https://eur-lex.europa.eu/eli/reg/2014/833/2026-07-24/eng ; https://finance.ec.europa.eu/system/files/2023-07/faqs-sanctions-russia-services-provision_en.pdf | R |
| US: OFAC sanctions bind US persons and can reach non-US companies that use US banks, US dollars or US cloud. Screening against the SDN list is standard. | OFAC regulations 31 CFR Ch. V | https://ofac.treasury.gov/ | U |
| UK: OFSI consolidated list. UN lists. | Sanctions and Anti-Money Laundering Act 2018 | https://www.gov.uk/government/publications/financial-sanctions-consolidated-list-of-targets | U |
| Encryption software exports: US EAR Category 5 Part 2; mass-market rules. For code we write ourselves, check if we bundle US-origin encryption. | EAR | https://www.bis.gov/ | U |
| India: SCOMET list for dual-use items. | Foreign Trade Policy | https://www.dgft.gov.in/ | U |
| Practice: screen name, company, email domain and country at sign-up and again before delivery; block comprehensively sanctioned places; log the check and its result; recheck on list updates. | design | n/a | U |

### B17. Software licensing and IP in disputes

| Point | Why it matters | Official source | Status |
| :--- | :--- | :--- | :--- |
| Copyright in code stays with the author unless assigned in writing. India: assignment must be in writing and state rights, duration and territory, otherwise limits apply (five years, India, if not stated). | Copyright Act 1957 s.18-19 | https://www.indiacode.nic.in/ | U |
| Licence delivered with the project: say if it is exclusive or not, the field of use, the right to modify, sub-licence, and when it starts (after full payment). Keep the signed licence, the version delivered, and the file hashes. | contract design | n/a | U |
| Third-party and open-source components: keep a list with licences; do not hide copyleft code in a closed licence. | contract design | n/a | U |
| Delivery evidence: delivery log, download log with IP and time, acceptance click, licence file hash. These are also Razorpay and Visa chargeback evidence. | Razorpay disputes docs; Visa guide | links in B6 | R |
| Warranty and limits: a cap on liability and an exclusion of indirect loss are common. Consumer law limits them for consumers. | Unfair terms rules | links in B6 | U |
| Governing law and venue: choose Indian law and an Indian venue or arbitration for businesses. For EU/UK consumers a clause cannot remove their local mandatory rights. | Rome I Reg 593/2008 Art 6 | https://eur-lex.europa.eu/eli/reg/2008/593/oj | U |
| Support after delivery: 3 months free, then paid. State what "support" covers (bug fixes against the delivered spec, not new features), start date, and how to claim. | owner decision; Consumer Rights Act 2015 and Directive 2019/770 conformity period (check) | n/a | U |

---

## C. Where a lawyer or CA still adds value, and where they do not

### Needed (six narrow items)

1. **Terms, refund and credit text for consumers (one review).** A consumer-law lawyer reads the final Terms and the "Refunds and credit" page once for India, the EU and the UK. Reason: whether turning cash refunds into credit is enforceable against EU and UK consumers is not settled in the sources read.
2. **Prepaid balance status.** An Indian advocate (RBI payments) writes a short opinion on whether the balance is a regulated prepaid instrument, and a EU/UK lawyer on e-money. Reason: not researched; wrong answer could mean an unlicensed payment product.
3. **Tax filings by a CA.** Registering GST export treatment and filing the LUT; EU non-Union OSS registration; UK VAT registration; and the treatment of advances and unused credit. These are filings and signatures.
4. **Aadhaar route in writing.** A lawyer or the KYC provider's compliance team confirms, in a signed document, whether Arknox must be a registered sub-KUA, what we may keep, and the contract terms. Reason: the primary UIDAI text on storage by non-KUA firms was not read.
5. **EU and UK representative.** Appoint a representative under GDPR Art 27 and UK GDPR Art 27, if the lawyer confirms we need one. This is a signed mandate with a service provider.
6. **Incident or dispute that reaches a regulator or court.** A reportable breach, a DPDP Board matter, a consumer court or a chargeback arbitration. Hire counsel at that moment.

### Not needed (we can do these from this baseline)

- Writing the privacy notice, cookie notice, imprint and grievance page.
- Consent records, rights tools, retention jobs, sanctions screening, breach runbook, age gate.
- Security work, logging, vendor agreements using the vendors' standard data processing terms.
- Invoice layout and fields once the CA confirms the tax treatment.
- Accessibility work.

### Points I could not settle from official sources

- Whether a non-KUA private company may hold the full Aadhaar number (primary UIDAI text and the vault FAQ were not read).
- The exact text and effect of the 2025 Aadhaar Authentication amendment.
- Aadhaar Act penalty amounts.
- Whether credit instead of cash satisfies a consumer's legal reimbursement right.
- Prepaid balance regulation (RBI and EU).
- Whether the EU withdrawal exception for "made to specification" helps custom software.
- Whether India has an EU/UK adequacy decision (expected: no).
- Exact DPDP Act section numbers and penalty amounts.
- Whether SPDI Rules end on the date DPDP starts in full.
- WhatsApp Business policy text.
- GST rules on advances, credit notes, invoice timing and e-invoice threshold.
- EU B2B reverse charge text and UK VAT overseas-seller text.
- Retention periods in section B14 other than CERT-In and DPDP logs.
- Pages were read through search extracts, not opened in full. Each "R" item should be checked on the page before it goes in a policy.

---

## D. Product features this baseline forces

Spec names are files in `docs/specs`. A new spec is marked (new).

| Feature | What it must do | Specs it touches |
| :--- | :--- | :--- |
| Consent and acceptance records | Store each acceptance: user, org, UTC time, IP, user agent, document type, version, text hash, language, order or quote pid, boxes ticked. Withdrawal waiver box for EU/UK consumers. Marketing consent separate from terms. Confirmation email. | `sales-documents.md`, `sales-backend.md`, `store.md`, `projects-billing.md`, `panel-auth-screens.md`, `email.md`, `compliance-consent.md` (new) |
| Buyer type and withdrawal-waiver step | Ask business or consumer, country, VAT ID. For EU/UK consumers show express request to start now, acknowledgement of lost withdrawal right, and send a confirmation. | `store.md`, `projects-billing.md`, `payments-razorpay.md`, `billing-backend.md` |
| Refund and credit rule | No cash refund for change of mind; unused paid money becomes balance credit; clear text before payment; legal-remedy path for defects; credit-note document. | `balance.md`, `payments-razorpay.md`, `billing-backend.md`, `sales-documents.md`, `admin-client-account.md` |
| Download, correct, delete my data | Self-service export (JSON/PDF), correction, deletion request with record-duty exceptions, status and deadline tracker (answer within one month). | `account-extras.md`, `panel-dashboard.md`, `activity-log.md`, `admin-client-account.md`, `jobs.md` |
| Grievance and privacy contact page | Public page with grievance officer, 48-hour acknowledgement, one-month answer, ticket reference, privacy email. Admin queue with timers. | `content.md`, `admin.md`, `email.md`, `seo-service.md` |
| Cookie banner and notice | Essential-only by default; if any analytics is added, a banner with equal Accept/Reject, stored choice, withdraw link; Global Privacy Control honoured. | `content.md`, `seo-service.md`, `panel-dashboard.md` |
| Invoice fields | Seller and buyer legal names and addresses, GSTIN or VAT ID, invoice number, UTC date, SAC/HSN, place of supply, tax lines, currency, export/LUT note, reverse charge note, credit note link. Money in minor units. | `sales-documents.md`, `sales-backend.md`, `billing-backend.md`, `projects-billing.md`, `balance.md` |
| Tax and location evidence | Store buyer country with two proofs (billing, IP), VAT ID check result, tax decision and reason per invoice. | `billing-backend.md`, `sales-backend.md`, `payments-razorpay.md` |
| Retention schedule | Table of record types with periods; scheduled deletion jobs; legal-hold flag; KYC image deletion; log expiry (180 days minimum for security logs). | `jobs.md`, `activity-log.md`, `kyc-verification.md`, `deploy-hardening.md`, `hosting.md` |
| Breach runbook | Written steps, contacts list, clock tracker (6 h CERT-In, 72 h Board, 72 h EU/UK), record template, test drill. | `deploy-hardening.md`, `hosting.md`, `admin.md`, `activity-log.md` |
| KYC data minimisation | Never store full Aadhaar number; store provider reference, last 4, result, time, consent. Selfie and document: purpose text, explicit consent, encrypted storage, deletion date, access log. | `kyc-verification.md`, `kyc-wireframe.md`, `kyc-legacy-rules.md`, `admin-client-account.md` |
| Sanctions and country check | Screen at sign-up, before delivery and on list updates; block list; manual review state; log results. | `kyc-verification.md`, `store.md`, `projects-billing.md`, `project-delivery.md`, `admin.md` |
| Age gate | 18+ declaration or date of birth at sign-up; refuse and delete under 18. | `panel-auth-screens.md`, `account-extras.md` |
| Marketing consent and opt-out | Separate opt-in per channel; unsubscribe link and postal address in every marketing email; suppression list; SMS templates and header registration (later); transactional and marketing streams kept apart. | `email.md`, `festival-campaigns.md`, `account-extras.md`, `jobs.md` |
| Processor and sub-processor register | List of vendors, data shared, country, transfer tool, signed data processing agreement date. Public sub-processor page. | `hosting.md`, `email.md`, `payments-razorpay.md`, `kyc-verification.md`, `content.md` |
| Public legal pages and imprint | Terms, privacy, cookies, refunds and credit, support policy, company details and imprint, acceptable use; versioned; English authoritative. | `content.md`, `seo-service.md`, `store.md` |
| Delivery and licence evidence | Delivery log, download log (IP, time), licence file hash, acceptance click, third-party licence list; export as a dispute pack for Razorpay/Visa/court (with a BSA s.63 certificate template). | `project-delivery.md`, `project-delivery-legacy-rules.md`, `payments-razorpay.md`, `activity-log.md` |
| Support policy engine | 3-month free support window starts at delivery; paid add-on afterwards; clear scope text. | `project-delivery.md`, `projects-billing.md`, `store.md` |
| Accessibility baseline | WCAG 2.1 AA checks in design and test; keyboard, contrast, labels, right-to-left. | `panel-dashboard.md`, `panel-auth-screens.md`, `content.md` |
| Audit log of privacy actions | Record exports, deletions, KYC views, consent changes with actor and time. | `activity-log.md`, `activity-log-mine.md`, `admin.md` |
