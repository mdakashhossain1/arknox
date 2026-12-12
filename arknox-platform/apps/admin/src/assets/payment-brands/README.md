# Payment brand marks

Official symbol files, stored unchanged. They identify the payment provider next to its name and
are the only exception to the Hugeicons rule. Bank transfer has no brand and uses the Hugeicons
bank icon.

| File | Source | Fetched |
| :--- | :--- | :--- |
| `razorpay.png` | https://d6xcmfyh68wv8.cloudfront.net/newsroom-content/uploads/2022/08/cropped-razorpay-favicon-192x192.png (site icon of https://razorpay.com/newsroom/brand-assets/) | 2026-12-13 |
| `cashfree.png` | https://cdn.prod.website-files.com/6a60525e5f4d2e4f1faed952/6a9071adf2e50b884a7b33cd_Icon.png (site icon of https://www.cashfree.com/) | 2026-12-13 |

## Terms

- Razorpay: the brand assets page says all Razorpay trademarks, logos and brand elements are
  subject to Razorpay's Usage Agreement. The agreement text was not found on that page.
- Cashfree: no published logo usage terms were found. The old press kit address now redirects to
  the news room.
- Both marks remain the property of their owners. Get written confirmation from each provider, as
  part of merchant onboarding, before release.

## Dark mode

Neither site offers a symbol-only file for dark backgrounds, so each mark sits on a white tile in
both themes and is never recoloured. Razorpay publishes a reversed full logo at
https://d6xcmfyh68wv8.cloudfront.net/newsroom-content/uploads/2021/02/white.png and Cashfree one at
https://cdn.prod.website-files.com/6a60525e5f4d2e4f1faed952/6a8f2837a13a21b860442d8b_cashfree-white-logo.svg
if a full logo on dark is needed later.

## Adding a gateway

Put its official mark in this folder, note the source and terms above, and add one entry to `src/gateways.ts`.
