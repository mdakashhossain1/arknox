# KYC consent text

> DRAFT for owner and lawyer review. Not legal advice.
> Shown on step 2 of the identity check, before the Aadhaar number is asked. One checkbox. Without it no provider call is made.
> The platform stores: text version id, language shown, time (UTC), network part of the IP address, person pid.
> Hindi and Arabic follow once the English is approved. English is the authoritative text.

**Text version:** `kyc-consent-en-[[KYC_CONSENT_VERSION]]` · **Language:** English

---

## Screen: route A, Aadhaar OTP

**Heading:** Before we verify you

We check your identity once. We do it to protect you and us from fraud, and to have proof of who agreed to the project if there is a dispute.

**What we ask for**
- Your Aadhaar number and the one-time code sent to the mobile linked to it.

**What we do with it**
- We send them to [[ID_PROVIDER]], who asks UIDAI to confirm it is you.
- We receive your name, date of birth and, if given, city, state and postcode.

**What we keep**
- Your name and date of birth.
- The last 4 digits of your Aadhaar number only.
- The provider's reference for this check, and the result.
- Your consent: the time, the language and the network part of your IP address.

**What we never keep**
- Your full Aadhaar number.
- The one-time code.

**How long:** [[KYC_RETENTION_PERIOD]] [[OWNER TO CONFIRM]]

**Who can see it:** only our owner and finance staff. Each time they open it, it is logged.

**Your choice**
- Using Aadhaar is your choice. You can upload an ID document instead. [[OWNER TO CONFIRM]]
- You can withdraw consent by writing to [[PRIVACY_EMAIL]]. We will not start a new check. Records we must keep stay.
- You are at least 18 years old.

**Checkbox (not ticked):**
☐ I agree that Arknox may verify my identity with my Aadhaar number and keep the details listed above.

**Buttons:** [Continue]  [Upload an ID instead]  [Cancel]

*Full details: Privacy Policy [[PRIVACY_URL]].*

---

## Screen: route B, ID document and selfie

**Heading:** Before you upload

We check your identity once, to protect you and us from fraud and to have proof of who agreed to the project.

**What we ask for**
- A photo of your ID document, and a selfie.

**What we do with it**
- A member of our staff compares the face on the selfie with the ID, by eye. We do not use automatic face matching. [[OWNER TO CONFIRM]]

**What we keep**
- The document photo, the selfie, the staff decision and reason, and your consent record.

**How long:** [[KYC_IMAGE_RETENTION_PERIOD]] [[OWNER TO CONFIRM]]

**Who can see it:** only our owner and finance staff. Each time they open it, it is logged.

**Checkbox (not ticked):**
☐ I agree that Arknox may keep my ID document and selfie for the time stated, to verify my identity.

**Buttons:** [Continue]  [Cancel]

---

## Add-on for companies

**Checkbox (not ticked):**
☐ I am authorised to act for [company name] and to bind it.

---

## Notes for the builder

- Never pre-tick. Never combine with the Terms checkbox.
- Show the text in the person's language. Record the version and language shown. If the text is not available in the chosen language, show English.
- Do not show this text for people who pick a route we do not offer in their country.
- A second checkbox for keeping the full number must not exist while the vault option is off. [[OWNER TO CONFIRM: owner decision is "never stored"]]
