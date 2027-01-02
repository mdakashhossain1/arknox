# Payment gateway marks

Used only to name the gateway a customer pays with. Files are unchanged: do not recolour,
crop or redraw them. They sit on a white tile so they read the same in both themes.

Fetched 2026-12-13. These are the square marks each company serves as its own site icon,
not files from a downloadable press kit.

| File | Source |
| :--- | :--- |
| `razorpay.png` | `https://d6xcmfyh68wv8.cloudfront.net/newsroom-content/uploads/2022/08/cropped-razorpay-favicon-192x192.png`, the icon of `https://razorpay.com/newsroom/brand-assets/` |
| `cashfree.png` | `https://cdn.prod.website-files.com/6a60525e5f4d2e4f1faed952/6a9071adf2e50b884a7b33cd_Icon.png`, the icon of `https://www.cashfree.com/` |

A new gateway needs one entry in `src/projects/gateways.ts` and its mark here.

## Terms

- Razorpay: the brand assets page says all Razorpay trademarks and logos are subject to
  Razorpay's Usage Agreement. The page does not link to that agreement.
- Cashfree: no published logo terms were found, and its press kit address redirects to the
  news room. Contact `media@cashfree.com` for approval and an official kit.

Confirm both before launch. The trademarks belong to their owners.

## DigiLocker mark

`src/identity/DigiLockerMark.tsx` renders a temporary clean vector badge on a white tile
for the DigiLocker verification flow. Replace it with an approved official DigiLocker brand
asset before launch if required by MeitY / NeGD branding guidelines.
