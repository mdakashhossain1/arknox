# Arknox: अपने PC पर चलाने और टेस्ट करने की पूरी guide

24 दिसंबर 2026। Branch `integration`, commit `dd65449c`।

## Contents

1. [छोटा सार](#1-छोटा-सार)
2. [PC पर चलाने के steps](#2-pc-पर-चलाने-के-steps)
3. [सबसे ज़रूरी tests](#3-सबसे-ज़रूरी-tests)
4. [क्या जँचा है और क्या नहीं](#4-क्या-जँचा-है-और-क्या-नहीं)
5. [किस branch में क्या code है](#5-किस-branch-में-क्या-code-है)
6. [कौन से features बने या upgrade हुए](#6-कौन-से-features-बने-या-upgrade-हुए)
7. [बनाते समय कहाँ problem आई](#7-बनाते-समय-कहाँ-problem-आई)
8. [Findings: जो अभी बाकी या गलत है](#8-findings-जो-अभी-बाकी-या-गलत-है)
9. [आपके फ़ैसले जो बाकी हैं](#9-आपके-फ़ैसले-जो-बाकी-हैं)
10. [और क्या-क्या generate हुआ](#10-और-क्या-क्या-generate-हुआ)
11. [कुछ न चले तो](#11-कुछ-न-चले-तो)

---

## 1. छोटा सार

- **सारा नया काम `integration` में है।** बाकी 34 काम वाली branches इसी के अंदर हैं। `main` 13 दिसंबर का है और उसे किसी ने नहीं छुआ।
- **Cashfree और hosting छोड़कर** पुराने project की वे सारी सुविधाएँ बन गई हैं जो आपने हटाने को नहीं कही थीं। Hosting की screens हैं, पर उनमें नक़ली data है।
- **Automatic tests:** API 448, admin 98 और panel 177, सब pass (23 दिसंबर, इसी commit पर, Linux में)।
- **Browser जाँच:** 23 दिसंबर के तीन दौर में 280, 368 और 239 checks pass हुए, 0 fail। ये headless Chrome में हुए, असली phone या Windows पर नहीं।
- **सबसे बड़ी चीज़ें जो किसी ने असल में नहीं देखीं:** Razorpay की असली window, नए code की असली PDF, Google sign-in, Turnstile, और अगले महीने का अपने-आप बनने वाला bill।

इस guide में हर test पर तीन में से एक निशान है:

- **[Browser में pass]** असली Chrome में चलाकर देखा गया।
- **[सिर्फ़ tests में pass]** automatic test pass है, screen पर किसी ने नहीं देखा।
- **[नहीं जँचा]** किसी ने नहीं देखा। इसे आपको ही देखना है।

---

## 2. PC पर चलाने के steps

**ईमानदारी से:** मैं Linux पर हूँ, आपका PC Windows है। इसलिए:

| Step | मैंने क्या किया |
| :--- | :--- |
| Git से `integration` लाना, stash और वापसी | इन्हीं commands को एक अलग copy पर चलाकर देखा, चले |
| नया database बनाना | वही SQL Linux के PostgreSQL 16 पर चलाई, चली |
| `development.local.yaml` में बदलाव | वही बदलाव Linux पर करके देखा, नतीजा सही YAML है |
| API, panel, admin, website चलाना | मैंने इस बार नहीं चलाए। 23 दिसंबर को यही commit Linux पर चला था और उसी पर browser जाँच हुई थी |
| PowerShell की commands, Mailpit, Tectonic, tunnel | सिर्फ़ code, config और docs पढ़कर लिखे, **Windows पर नहीं चलाए** |

### 2.1 क्या-क्या चाहिए

| चीज़ | कौन सा |
| :--- | :--- |
| Node.js | 24 का नया LTS (कम से कम 24.15)। GitHub CI भी 24 पर है |
| Rust | `rustup update stable` |
| PostgreSQL | आपका portable वाला, `%LOCALAPPDATA%\arknox-dev` में |
| Mailpit | Windows वाली zip, GitHub `axllent/mailpit` के releases से। हर mail यहीं दिखेगी |
| Authenticator app | Google Authenticator या कोई और, staff sign-in के लिए |
| Browser के 2 profile | एक में client panel, दूसरे में admin। वजह 2.8 में है |

### 2.2 अपना local काम बचाकर `integration` पर जाना

Repo के folder में PowerShell खोलें:

```powershell
git status
git fetch origin
git stash push -u -m "integration से पहले"
git switch integration
git pull --ff-only
git log --oneline -1
```

- आखिरी line में `dd65449c` या उससे नया commit दिखना चाहिए।
- `git status` में कोई बदली हुई file न दिखे, तो `git stash` वाली line छोड़ दें।
- Git-ignored folders को कुछ नहीं होगा।

अपने पुराने काम पर लौटना हो तो:

```powershell
git switch main
git stash pop
```

`main` की जगह वही branch लिखें जिस पर आप पहले थे। `git stash pop` तभी चलाएँ जब ऊपर stash किया था।

### 2.3 Database: एक नया, अलग

पुराने database पर `integration` चलाने से उसमें 32 नई migrations चढ़ जाएँगी, और फिर उसी database पर `main` का API चालू नहीं होगा। इसलिए testing के लिए नया database बनाएँ। पुराना वैसा ही रहेगा।

PostgreSQL चालू करें (Windows restart के बाद हर बार):

```powershell
$pg = "$env:LOCALAPPDATA\arknox-dev"
& "$pg\pg\pgsql\bin\pg_ctl.exe" -D "$pg\data" -l "$pg\pg.log" -o "-p 5432 -c listen_addresses=127.0.0.1" start
```

नया database, सिर्फ़ एक बार (`arknox-platform\apps\api` में):

```powershell
$pg = "$env:LOCALAPPDATA\arknox-dev"
$url = (Select-String -Path config\development.yaml -Pattern 'postgres://[^"]+' | Select-Object -First 1).Matches[0].Value
& "$pg\pg\pgsql\bin\psql.exe" ($url -replace '/arknox_api_development$', '/postgres') -c "CREATE DATABASE arknox_integration"
```

Migrations अलग से नहीं चलानी, API start होते समय खुद चलती हैं। कोई seed data नहीं है, data आप 3.0 में बनाएँगे।

### 2.4 अपनी local config

यह `config\development.local.yaml` बनाता है। Git इसे ignore करता है। इसमें नया database और SMS का test driver (`log`) जुड़ जाता है, जो SMS भेजने की जगह code को API के terminal में लिखता है।

```powershell
$t = [IO.File]::ReadAllText("$PWD\config\development.yaml")
$t = $t.Replace('arknox_api_development', 'arknox_integration')
$t = $t -replace '(?m)^settings:[ \t]*\r?$', "settings:`n  sms:`n    driver: log"
[IO.File]::WriteAllText("$PWD\config\development.local.yaml", $t)
```

जब भी `integration` में `development.yaml` बदले, यह block फिर चलाएँ।

### 2.5 Staff की key, सिर्फ़ एक बार

इस key के बिना authenticator, quotation के code और खाता delete करने के code नहीं चलेंगे। Key repo के बाहर रहती है:

```powershell
$dev = "$env:LOCALAPPDATA\arknox-dev"
$bytes = New-Object byte[] 32
[Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
@"
`$env:STAFF_SECRET_KEY = '$([Convert]::ToBase64String($bytes))'
`$env:STAFF_SECRET_KEY_ID = '1'
"@ | Set-Content "$dev\arknox-env.ps1"
```

इसे दोबारा न चलाएँ। Key बदली तो staff का authenticator फिर से जोड़ना पड़ेगा।

### 2.6 सब चालू करना: 5 terminals

**Terminal 1, Mailpit** (जहाँ zip खोली है):

```powershell
.\mailpit.exe
```

Mail यहाँ दिखेंगी: `http://localhost:8025`

**Terminal 2, API** (`arknox-platform\apps\api`):

```powershell
. "$env:LOCALAPPDATA\arknox-dev\arknox-env.ps1"
cargo run -- start --server-and-worker
```

पहली बार build में देर लगती है। `--server-and-worker` ज़रूरी है, क्योंकि सारी mail और bills background worker से चलते हैं। पता: `http://127.0.0.1:5150`

**Terminal 3, client panel** (`arknox-platform\apps\panel`):

```powershell
npm ci
npm run dev
```

खोलें: `http://localhost:5173`

**Terminal 4, admin** (`arknox-platform\apps\admin`):

```powershell
npm ci
npm run dev
```

खोलें: `http://localhost:5174`

**Terminal 5, website** (`arknox-platform\apps\web`):

```powershell
npm ci
$env:ARKNOX_API_URL = "http://127.0.0.1:5150"
$env:ARKNOX_PANEL_URL = "http://localhost:5173"
npm run build
npm run preview
```

खोलें: `http://localhost:4321`

- API चालू होने के बाद ही website build करें। Blog, FAQ, Store और social links **build के समय** API से आते हैं।
- Admin में content बदलने के बाद website पर देखने के लिए `npm run build` फिर चलाएँ।
- `ARKNOX_PANEL_URL` न हो तो Store में Buy button नहीं दिखता। यह जानबूझकर है।
- Redirects और headers देखने हों, तो `npm run preview` की जगह `npx wrangler dev` चलाएँ।

### 2.7 पहला Owner बनाना

API एक बार चल जाए, तब नए terminal में (`arknox-platform\apps\api`):

```powershell
. "$env:LOCALAPPDATA\arknox-dev\arknox-env.ps1"
.\target\debug\arknox_api-cli.exe task staff_owner email:aap@example.com
```

`aap@example.com` की जगह अपना email लिखें। Terminal में एक बार चलने वाला link आएगा, जो 24 घंटे चलता है। उसे admin वाले browser profile में खोलें, password रखें, authenticator जोड़ें और backup codes बचा लें।

सीधे `.exe` चलाने से server रोकना नहीं पड़ता।

### 2.8 Panel और admin अलग browser profile में खोलें

`localhost` पर cookie port का फ़र्क नहीं करती। एक ही profile में admin में sign in करते ही panel से sign out हो जाएँगे। यह bug नहीं है। जैसे panel Chrome में और admin Edge में खोलें।

### 2.9 रोज़ वाला अपने-आप चलने वाला काम

PC पर इसे कोई अपने-आप नहीं चलाता। Auto-pay, monthly bill, reminder और birthday mail जाँचने के लिए खुद चलाएँ:

```powershell
. "$env:LOCALAPPDATA\arknox-dev\arknox-env.ps1"
.\target\debug\arknox_api-cli.exe task jobs schedule:daily
```

API (server और worker) चालू रहना चाहिए। एक दिन में दोबारा चलाने पर कोई काम दो बार नहीं होना चाहिए।

### 2.10 Razorpay test mode

1. Razorpay dashboard को **Test Mode** में रखें और test key बनाएँ। Live key यहाँ न डालें। API खुद भी live key लेने से मना करता है।
2. Razorpay को आपके PC तक webhook भेजना होता है, इसलिए एक tunnel चाहिए, जैसे `cloudflared` या `ngrok`:

   ```powershell
   cloudflared tunnel --url http://127.0.0.1:5150
   ```

3. Dashboard में webhook जोड़ें। पता: `https://<tunnel का पता>/api/v1/webhooks/razorpay`। Events: `payment.captured`, `order.paid`, `refund.processed`, `payment.dispute.created`, `payment.dispute.lost`। Webhook secret खुद बनाएँ, कम से कम 16 अक्षर। Payment capture automatic रखें।
4. `%LOCALAPPDATA%\arknox-dev\arknox-env.ps1` को Notepad में खोलकर ये lines जोड़ें:

   ```powershell
   $env:RAZORPAY_ENABLED = 'true'
   $env:RAZORPAY_KEY_ID = '<test key id>'
   $env:RAZORPAY_KEY_SECRET = '<test key secret>'
   $env:RAZORPAY_WEBHOOK_SECRET = '<जो secret webhook में डाला>'
   $env:RAZORPAY_CURRENCIES = 'INR'
   ```

5. API बंद करके terminal 2 की दोनों lines फिर चलाएँ।

**Tunnel के बिना** window खुलेगी और payment हो जाएगा, पर Arknox में पैसा नहीं दिखेगा। पैसा सिर्फ़ webhook से जुड़ता है। Tunnel चलते समय आपका local API internet से खुला रहता है, इसलिए test के बाद उसे बंद कर दें।

### 2.11 असली PDF (Tectonic)

इसके बिना quotation **issue नहीं होगी**, और quotation या receipt की PDF भी नहीं बनेगी। बाकी सब चलेगा।

1. `C:\arknox-tools` folder बनाएँ। उसमें Tectonic के Windows build (GitHub `tectonic-typesetting/tectonic` releases) का `tectonic.exe` रखें। Code 0.17.0 पर देखा गया था।
2. `C:\arknox-tools\fonts` में Google Fonts से ये 8 files रखें (zip के `static` folder में मिलती हैं), नाम ठीक यही हों:
   - `NotoSans-Regular.ttf`, `NotoSans-Bold.ttf`, `NotoSans-Italic.ttf`, `NotoSans-BoldItalic.ttf`
   - `NotoSansDevanagari-Regular.ttf`, `NotoSansDevanagari-Bold.ttf`
   - `NotoNaskhArabic-Regular.ttf`, `NotoNaskhArabic-Bold.ttf`
3. `config\development.local.yaml` में `settings:` के ठीक नीचे यह जोड़ें और API फिर चलाएँ:

   ```yaml
     pdf:
       tectonic: "C:/arknox-tools/tectonic.exe"
       fonts_dir: "C:/arknox-tools/fonts"
       only_cached: false
   ```

पहली PDF पर Tectonic internet से अपनी files लाता है। Code 30 सेकंड में रोक देता है, इसलिए पहली कोशिश fail हो सकती है, तो दोबारा करें। **यह हिस्सा Windows पर किसी ने नहीं चलाया।** न चले, तो 11 देखें और बाकी tests करते रहें।

---

## 3. सबसे ज़रूरी tests

क्रम इस हिसाब से है कि गलत निकले तो नुकसान कितना होगा: पैसा, sign-in और access, data मिटना, फिर बाकी। समय कम हो तो **A1 से A6 और B1 से B4** ज़रूर करें।

### 3.0 पहले यह data बनाएँ

- [ ] **Client:** panel (`localhost:5173`) में **Create account** से खाता बनाएँ, Mailpit में verify link दबाएँ। यह client अपने-आप admin की **Clients** list में आ जाता है।
- [ ] **दूसरा client:** अलग email से एक और खाता बनाएँ। B3 में लगेगा।
- [ ] **बैंक खाता (नक़ली नंबर):** admin > **Settings > Company > Add bank account**, authenticator code से save करें, फिर **Show to clients** चालू करें।
- [ ] **Bank transfer चालू:** admin > **Billing > Settings > Clients can report bank transfers**, code डालें। हर code एक ही बार चलता है, अगले काम के लिए नए code का इंतज़ार करें।
- [ ] **Project:** admin > **Projects > New project**, list से पहला client चुनें, currency INR, रकम ₹1,00,000, advance अभी न डालें। फिर project के **Payments** tab में किस्तें बनाएँ: ₹20,000 आज की तारीख़ पर और ₹30,000 अगले महीने।

Tax 18% **sample** है, इसलिए ₹20,000 की किस्त पर ₹23,600 दिखेगा।

### A. पैसा

- [ ] **A1. Bank transfer, शुरू से अंत तक** · **[Browser में pass]**
  - **कहाँ:** panel > **Projects** > project > **Pay** > **Bank transfer**।
  - **भरें:** reference `TEST-UTR-1` और एक PNG, फिर **Submit for approval**।
  - **होना चाहिए:** किस्त पर "Waiting for approval" दिखे और उस पर Pay न रहे। Admin > **Billing > Approvals** में card आए और **View file** से file खुले।
  - **फिर:** **Approve** में मिली रकम डालें। किस्त paid हो, client को mail आए, और panel > **Payments** में receipt number दिखे।
  - **यह भी देखें:** Approvals में hosting वाले cards नक़ली sample हैं, उन्हें approve करने का कोई मतलब नहीं।

- [ ] **A2. गलत bank transfer रुकता है या नहीं** · **[Browser में pass; पुराना reference दोबारा: सिर्फ़ tests में pass]**
  - **दूसरे client से वही reference `TEST-UTR-1` भेजें:** card पर "Reference already used" दिखे और approve न हो।
  - **Reject:** 2 अक्षर की वजह पर button बंद रहे। सही वजह लिखने पर client को वह mail और panel में दिखे।
  - **माँगी रकम से ज़्यादा approve करें:** Finance role न कर पाए, Owner से code माँगा जाए।

- [ ] **A3. Razorpay की असली window** · **[नहीं जँचा]** · पहले 2.10 करें
  - **कहाँ:** panel > project > **Pay** > **Razorpay** > **Pay … with Razorpay**। Card Razorpay की docs के test cards वाला लें, असली card नहीं।
  - **सफल payment:** "… paid to this project." आए, किस्त paid हो, receipt mail आए, और रकम एक ही बार जुड़े।
  - **बीच में window बंद करें:** "The payment was not completed." आए और कुछ न जुड़े।
  - **किस्त से ज़्यादा दें:** पहले चुनी किस्त, फिर सबसे पुरानी बाकी किस्त भरे, बचा पैसा balance में जाए।
  - **Dashboard से refund करें:** balance अपने-आप न घटे, पर admin > **Audit log** में entry आए।
  - **Admin > Settings > Payments:** "On · Test mode" दिखे और कोई secret न दिखे।

- [ ] **A4. Transfer से रुकी किस्त पर online payment** · **[सिर्फ़ tests में pass]**
  - **करें:** एक किस्त पर bank transfer भेजकर approve न करें। फिर उसी project में Razorpay से पैसा दें।
  - **होना चाहिए:** पैसा रुकी हुई किस्त पर न लगे, दूसरी बाकी किस्तों या balance में जाए।

- [ ] **A5. Staff का payment दर्ज करना** · **[Browser में pass]**
  - **कहाँ:** admin > project > **Payments** > **Record payment**।
  - **UPI, bank transfer या cheque, reference खाली:** save न हो। Cash पर reference न माँगे।
  - **किस्त न चुनें ("Oldest unpaid first"):** सबसे पुरानी बाकी किस्त पहले भरे।
  - **बाकी से ज़्यादा रकम:** code माँगे और ज़्यादा वाला हिस्सा client के balance में जाए।
  - **Save दो बार जल्दी दबाएँ:** payment एक ही दर्ज हो।
  - **ध्यान दें:** दर्ज payment को admin screen से उल्टा नहीं कर सकते (8.1 देखें)। असली data पर सोचकर करें।

- [ ] **A6. Balance और auto-pay** · **[Browser में pass]**
  - **कहाँ:** admin > **Clients** > client > **Balance** > **Adjust**, ₹50,000 और एक वजह लिखें। Code माँगना चाहिए। यह A1 और A5 के बाद करें, नहीं तो auto-pay आज वाली किस्त पहले ही काट देगा।
  - **होना चाहिए:** आज due किस्त balance से अपने-आप कटे, सिर्फ़ एक बार, और हिसाब दोनों जगह एक जैसा दिखे।
  - **फिर:** panel > **Balance** में Projects का auto-pay बंद करें और एक नई किस्त आज की बनाएँ। वह नहीं कटनी चाहिए।

- [ ] **A7. Monthly service का अगला bill** · **[पहला bill Browser में pass; अपने-आप बनने वाला bill सिर्फ़ tests में pass]**
  - **आज:** admin > **Monthly services > New service**, शुरू की तारीख़ **आज**। पहला bill तुरंत बने और mail आए।
  - **Job जाँचने के लिए:** दूसरी service बनाएँ, शुरू की तारीख़ **कल** (महीने की 28 तारीख़ तक)। कल 2.9 वाली command चलाएँ, तब bill बनना चाहिए। Command फिर चलाएँ, दूसरा bill न बने।
  - **जनवरी वाला असली bill:** उसी तारीख़ पर दिखेगा। तब तक इसे pass न मानें।

- [ ] **A8. Quotation से project तक** · **[Browser में pass, पर नक़ली PDF के साथ]** · पहले 2.11 करें
  - **कहाँ:** admin > **Sales** > lead बनाएँ > **New quotation** > **Issue** > **Send**।
  - **Client की तरफ़:** Mailpit में link खोलें (`/q` page), **Accept quotation**, नाम, पद, mail में आया 6 अंकों का code, और tick।
  - **होना चाहिए:** admin में project बने, रकम, tax और किस्तें quotation जैसी ही हों। गलत code पर मना हो। Withdraw के बाद link न खुले।
  - एक घंटे में 3 से ज़्यादा code नहीं मिलते, यह सुरक्षा के लिए है।

- [ ] **A9. Receipt और payment report** · **[Browser में pass, पर नक़ली PDF के साथ]**
  - **कहाँ:** panel > **Payments** > receipt download और **Download CSV**।
  - **देखें:** रकम, tax, तारीख़, company का नाम-पता, ₹ का निशान, और हिंदी-Arabic के अक्षर टूटे तो नहीं।

- [ ] **A10. Exchange rate** · **[Browser में pass: rate confirm और reject; बाकी सिर्फ़ tests में pass]**
  - **करें:** USD का project बनाएँ, client के INR balance में पैसा रखें, 2.9 वाली command चलाएँ। Internet चाहिए।
  - **होना चाहिए:** USD किस्त INR balance से कटे और rate दिखे। Rate करीब 20% से ज़्यादा बदले तो वह **Billing > Approvals** में Owner का इंतज़ार करे।

### B. Sign-in और access

- [ ] **B1. Client का sign-in** · **[Browser में pass]**
  - `password123` जैसा आसान password मना हो। गलत password पर मना हो।
  - **Forgot password?** की mail से नया password बने और वही link दोबारा न चले।
  - Sign out के बाद browser का Back दबाने से panel न खुले।

- [ ] **B2. Staff का sign-in और roles** · **[Browser में pass]**
  - Admin > **Staff > Invite staff** से एक Support और एक Finance बनाएँ।
  - **Support:** Projects, Billing, Sales, Settings न खुलें, URL सीधे लिखने पर भी नहीं।
  - **Finance:** Settings और Staff न खुलें।
  - **5 गलत codes:** खाता lock हो, सही code भी न चले, और mail एक ही आए।

- [ ] **B3. एक client दूसरे का data न देख पाए** · **[सिर्फ़ tests में pass]**
  - **करें:** पहले client के project page का पूरा URL copy करें और दूसरे client के sign-in में खोलें। Payments और store order के URL के साथ भी यही करें।
  - **होना चाहिए:** हर बार "Not found"। नाम या रकम ज़रा भी न दिखे।

- [ ] **B4. Client को suspend करना** · **[Browser में pass; keys बंद होना और quotation रुकना सिर्फ़ tests में pass]**
  - Admin > client > **Suspend**, वजह और नाम लिखें। Panel में notice आए, API keys बंद हों, quotation accept न हो। फिर **Unsuspend** करें।

- [ ] **B5. Google sign-in** · **[नहीं जँचा]**
  - Google Cloud Console में OAuth client (Web application) बनाएँ। Redirect पता admin > **Settings > Sign-in** में लिखा दिखेगा, उसे वहाँ डालें। फिर client id और secret admin में डालें।
  - **जाँचें:** नया खाता बने। उसी email का पुराना password वाला खाता हो, तो पहले password माँगे, सीधे न जोड़े। Cancel करने पर साफ़ संदेश आए।

- [ ] **B6. Turnstile (bot check)** · **[नहीं जँचा]**
  - Cloudflare की keys admin > **Settings > Sign-in** में डालें। Sign in, Create account और Forgot password पर जाँच दिखे।
  - **सावधानी:** keys गलत हुईं तो client panel में sign in रुक जाएगा। Admin का sign-in इससे नहीं रुकता, वहाँ से बंद कर दें।

### C. Data मिटना

- [ ] **C1. Client अपना खाता delete करे** · **[Browser में pass]**
  - **कहाँ:** panel > **Account > Delete my account**। इसके लिए अलग नक़ली खाता बनाएँ।
  - **रुकना चाहिए:** balance में पैसा हो, या bank transfer जाँच में हो।
  - **चलना चाहिए:** mail का code और password दोनों सही हों तभी। उसके बाद पुराना sign-in बंद हो, पर payments का record admin में रहे।

- [ ] **C2. हटाने वाले बाकी काम** · **[Browser में pass: lead की file, sender और bank account हटाना; बाकी हर जगह नहीं देखा]**
  - Content की post, store का product या file, monthly service (bill बनने से पहले) हटाकर देखें।
  - **होना चाहिए:** हटाने से पहले पूछे, और सिर्फ़ वही चीज़ हटे। जिस service का bill बन गया, वह delete न हो, सिर्फ़ **End service** हो।

- [ ] **C3. Store order रद्द करना** · **[सिर्फ़ tests में pass]**
  - Admin > **Store > Orders** में बिना payment वाला order cancel करें। उसका bill client से हट जाए।
  - Paid order पर **Mark refunded** करें। Download बंद हो जाए। **ध्यान दें:** इससे पैसा वापस नहीं जाता, वह अलग से करना होता है।

### D. बाकी features

- [ ] **D1. Store से खरीदना** · **[Browser में pass]**
  - Admin > **Store > New product**, picture और 1 MB से बड़ी ZIP डालें, **Put on sale**। Panel > **Store** से **Pay from balance** करके खरीदें, download करें।
  - Download की गिनती घटे, और वही link दोबारा न चले।
- [ ] **D2. Website का content** · **[Browser में pass]** · Admin > **Content** से एक post, एक FAQ और एक banner डालें। Website फिर build करें, दिखना चाहिए। Draft post न दिखे।
- [ ] **D3. Mail की भाषा** · **[Browser में pass]** · Panel हिंदी में करके एक payment दर्ज करें, mail हिंदी में आए। Arabic में दाएँ से बाएँ दिखे। Staff की mail सिर्फ़ English में है।
- [ ] **D4. Payment reminder** · **[Browser में pass]** · Admin > project > **Payments** में किस्त के menu से **Send reminder**। 12 घंटे के अंदर दोबारा भेजने पर मना हो। अपने-आप वाला reminder **Billing > Settings** में है और शुरू में बंद है।
- [ ] **D5. Maintenance mode** · **[Browser में pass]** · Admin > **Settings > General**। चालू करने पर panel बंद दिखे, admin चलता रहे। **बाद में बंद करना न भूलें।** Public website इससे बंद नहीं होती, जबकि admin का message कहता है कि होगी (8.1)।
- [ ] **D6. Phone verify** · **[Browser में pass, `log` driver से]** · Panel > **Account** में phone save करें, **Verify number**। Code API के terminal में "SMS not sent (log driver)" वाली line में मिलेगा। असली SMS नहीं जाता।
- [ ] **D7. Profile photo और birthday** · **[Browser में pass]** · Photo डालें और हटाएँ। Birthday आज की रखकर 2.9 वाली command चलाएँ, mail आए।
- [ ] **D8. Admin Home और Operations** · **[Browser में pass]** · Home पर मिला और बाकी पैसा आपके data से मेल खाए, INR और USD अलग रहें। **Operations** में daily run और jobs दिखें।
- [ ] **D9. भाषा, mobile और dark mode** · **[Browser में pass, असली phone पर नहीं जँचा]** · हिंदी के शब्द खुद पढ़ें, यह काम किसी मूल भाषी ने नहीं किया है।

**इन्हें असली मानकर test न करें:** panel और admin का **Hosting**, और admin का **Settings > Tax**। दोनों में नक़ली data है और बदलाव save नहीं होता। Admin में ऐसे pages पर "Sample data" लिखा आता है।

---

## 4. क्या जँचा है और क्या नहीं

### Browser में pass

| कब | क्या | नतीजा |
| :--- | :--- | :--- |
| 20 दिसंबर | Panel, admin, website का पहला पूरा दौर | कई चीज़ें fail हुईं, ठीक करके दोबारा जाँच में 22 में से 22 pass |
| 20 दिसंबर की रात | Dark mode, expired quotation, rate hold, website redirects | pass; Lighthouse के 5 pages पर हर score 100 |
| 23 दिसंबर | आधी बनी 9 में से 7 सुविधाएँ, तीसरा दौर | 280 pass, 0 fail, 4 नहीं जँचे |
| 23 दिसंबर | पुराने project की बाकी सुविधाएँ | 368 pass, 0 fail, 5 नहीं जँचे |
| 23 दिसंबर | आखिरी 9 छोटी कमियाँ | 239 pass, 0 fail |

20 दिसंबर की जाँच पुराने commit पर थी। उसके बाद बहुत code जुड़ा है, इसलिए quotation जैसे flows को आप नए code पर फिर देखें।

### सिर्फ़ automatic tests में pass

- Razorpay का पूरा flow, नक़ली Razorpay server के साथ
- Google sign-up का एक साथ save होना, और transfer से रुकी किस्त पर online payment
- अगले महीने का service bill
- एक client का दूसरे के data तक न पहुँचना
- पुराना bank reference दोबारा इस्तेमाल न होना, store order रद्द करना
- Payment को उल्टा करना (screen है ही नहीं)

### किसी ने नहीं जाँचा

- Razorpay की असली window, refund और dispute
- असली receipt PDF। Quotation PDF का नमूना 19 दिसंबर को असली Tectonic से बना था और आपने देखा था, पर app के अंदर से असली PDF नहीं बनी
- असली Google sign-in, असली Turnstile, असली SMS, असली email server
- 23 जनवरी 2027 वाला अपने-आप bill
- Windows पर कुछ भी, असली phone, असली domain पर HTTPS
- हिंदी और Arabic शब्द, किसी मूल भाषी से
- GitHub CI: यह सिर्फ़ `main` पर या pull request पर चलता है, इसलिए `integration` पर कभी नहीं चला

---

## 5. किस branch में क्या code है

नीचे की हर branch को मैंने `integration` से मिलाया: उनका हर commit `integration` में है। **आपको सिर्फ़ `integration` चाहिए।** छोटी branches बस इतिहास हैं।

### मुख्य branches

| Branch | क्या है | हालत |
| :--- | :--- | :--- |
| `integration` | सारा नया काम, `main` से 179 commits आगे | यही test करें |
| `main` | 13 दिसंबर का code: panel, admin की शुरुआती screens, staff sign-in | छुआ नहीं गया |
| `cloud-setup` | शुरुआती setup | `integration` में है |

### 19 दिसंबर: नींव

| Branch | क्या code है |
| :--- | :--- |
| `billing-step9-wire-pages` | Panel और admin के billing pages असली API पर |
| `billing-step10-exchange-rates` | रोज़ के exchange rate, दूसरी currency से auto-pay |
| `email-backend` | Settings > Email: connection, sender, किस mail के लिए कौन सा sender |
| `sales-core` | Company, bank, certificates, files, clients, leads |
| `claude/jobs-interface` | Background jobs |
| `ci-admin-panel-tests` | GitHub CI में admin और panel के tests |
| `fix-rate-attribution-server-overdue` | Exchange rate का credit link, overdue की तारीख़ server से |
| `admin-client-tabs-real` | Client page पर असली projects और balance |
| `mail-on-jobs` | Account और staff की mail background jobs से |
| `jobs-retention-cleanup` | 90 दिन पुरानी पूरी हो चुकी jobs की सफ़ाई |
| `decisions-and-steady-rate-limit-test` | आपके फ़ैसले docs में, एक अस्थिर test ठीक |

### 19 दिसंबर: आपकी मंज़ूरी के बाद

| Branch | क्या code है |
| :--- | :--- |
| `admin-approved-wireframe` | Admin Home और client search |
| `admin-client-account` | Client के members, keys, activity tabs और Suspend |
| `billing-rate-jump-hold` | Rate करीब 20% से ज़्यादा बदले तो auto-pay रोकना |
| `admin-rate-holds-screen` | उसे confirm या reject करने की screen |
| `razorpay-test-mode` | Razorpay का server वाला हिस्सा |
| `razorpay-checkout` | Panel में Razorpay की window |

### 19 दिसंबर: quotations

| Branch | क्या code है |
| :--- | :--- |
| `sales-quotation-pdf-sample` | PDF बनाने वाला हिस्सा और नमूना |
| `sales-quotations` | Quotation का server वाला हिस्सा |
| `sales-quotation-screens` | Admin की quotation screens |
| `sales-document-languages` | हिंदी और Arabic में quotation |
| `sales-acceptance` | Staff का acceptance दर्ज करना, project अपने-आप बनना |
| `sales-quotation-mail` | Quotation की mail |
| `sales-quotation-link` | Client का link, code और online accept |

### 20 से 23 दिसंबर

| Branch | क्या code है |
| :--- | :--- |
| `claude/project-thread-s6dx20` | रात की जाँच के fixes, client का `/q` page, बैंक form, हिंदी-Arabic mail |
| `claude/half-built-9` | Project mail, बैंक details, project पर Razorpay, profile, revenue cards, Payments status, Operations |
| `legacy-billing-transfers` | Bank transfer, reminders, receipts, payment report |
| `legacy-account-extras` | खाता delete, maintenance, social links, Turnstile, birthday, Google sign-in, SMS |
| `legacy-content` | Blog, FAQ, testimonials, portfolio, banners, search |
| `legacy-store-seo` | Store और monthly service |
| `legacy-review-fixes` | Security और code review के fixes |
| `legacy-browser-fixes` | Browser जाँच में मिले 11 bugs के fixes |
| `legacy-small-fixes` | आखिरी 9 कमियाँ। अभी `integration` के बराबर है |
| `claude/project-thread-ro8zkn` | खाली है, `main` के बराबर |

---

## 6. कौन से features बने या upgrade हुए

### पुराने project से upgrade होकर आए

| Feature | पुराने में | नए में क्या बेहतर है |
| :--- | :--- | :--- |
| Sign up, sign in, password | सादा login, OTP | Email verify, कमज़ोर password मना, हर device से sign out |
| Admin login | Password और 2FA | 2FA ज़रूरी, invite link, backup codes, 3 roles, audit log |
| Projects और किस्तें | सादी सूची | किस्त split, hold, रकम बदलना, हर बदलाव का record |
| Bank transfer | Reference और screenshot | एक reference दो बार नहीं चलता, रुकी किस्त सुरक्षित, reject की वजह client को |
| Razorpay | सीधा payment | पैसा सिर्फ़ signed webhook से जुड़ता है, एक payment एक ही बार |
| Receipt और report | HTML invoice | PDF receipt, तारीख़ से filter, CSV |
| Payment reminder | Cron से | हाथ से या अपने-आप, एक client को बार-बार नहीं |
| Monthly SEO सेवा | Cron, छूटा महीना खो जाता था | छूटा bill बाद में बन जाता है, pause और end |
| Store | एक product, Drive के links | Cart, private files, गिने हुए downloads |
| Blog और website content | Admin के editors | तीन भाषाएँ, scheduled post, website पर search |
| खाता delete | OTP से | Code और password दोनों, पैसा बाकी हो तो रुकता है |
| Google sign-in, Turnstile, maintenance, social links, birthday mail | सादी settings screen | Secrets encrypted, कभी वापस नहीं दिखते |
| Email settings | एक SMTP | कई connections और senders, test mail |
| Phone OTP | एक SMS provider पक्का | Provider बदला जा सकता है, अभी सिर्फ़ `log` driver |

### बिल्कुल नए, पुराने में नहीं थे

- Leads और quotations: PDF, mail, client का accept page, accept से project
- Client balance, auto-pay और दूसरी currency से payment
- Exchange rate की रोज़ की जाँच और rate hold
- Organizations और API keys
- Audit log, client suspend, Operations screen, revenue cards
- हिंदी, English और Arabic, दाएँ से बाएँ layout, dark mode

### जानबूझकर नहीं बने

- **Cashfree:** आपने छोड़ने को कहा।
- **Hosting और monitor:** रुका है, `arknox-monitor` repo जुड़ने तक।
- **KYC, employee records, raw code editors, client-admin messages:** आपके फ़ैसले से हटाए या टाले।

---

## 7. बनाते समय कहाँ problem आई

ये सब ठीक हो चुके हैं। Testing में इन जगहों को ध्यान से देखें, क्योंकि जहाँ एक बार गड़बड़ी निकली वहाँ और निकल सकती है।

| Feature | क्या गड़बड़ी निकली | अब |
| :--- | :--- | :--- |
| Store | 64 KB से बड़ी file upload नहीं होती थी | 25 MB तक चलती है |
| Razorpay से project payment | Project में लगना fail हो तो जमा पैसा भी खो सकता था | पैसा balance में बचा रहता है |
| Bank transfer | रुकी हुई किस्त पर online payment भी लग सकता था | मना होता है |
| Bank details | खाता save करने से transfer का switch बदल सकता था | सिर्फ़ अपने switch से बदलता है |
| Staff payment | किस्त न चुनने पर "already paid" आता था | सबसे पुरानी किस्त भरता है |
| खाता delete | Transfer जाँच में हो तब भी delete हो जाता था | रुकता है |
| Google sign-up | आधा खाता बन सकता था | सब एक साथ बनता है, नहीं तो कुछ नहीं |
| Exchange rate hold | रुके rate के दौरान पुराना rate भी बदल रहा था | फ़ैसले तक कुछ नहीं बदलता |
| Quotation link | Quotation की तारीख़ निकलने के बाद भी link चलता था | सही दिन बंद होता है |
| Client password | `password123` चल जाता था | मना होता है |
| Photos | Camera और जगह की जानकारी साथ जाती थी | हट जाती है |
| Website redirects | बाहर की site पर भेजने का रास्ता निकल सकता था | बंद |
| Phone पर pay dialog | Razorpay का error button के नीचे छिपता था | दिखता है |
| Settings > Payments | चेतावनी का link खाली audit log खोलता था | सही entries खुलती हैं |
| Arabic | US$ उल्टा दिखता था, नाम और रकम आपस में मिलते थे | ठीक |
| Monthly bill | नाम में `2026-12` आता था | महीने का नाम आता है, एक जगह छोड़कर (8.1) |

**काम में आई रुकावटें:**

- **Branches मिलाना:** कई tasks साथ चले, इसलिए migrations के नंबर और भाषा की files टकराईं। Content और Store की file types भी टकराई थीं।
- **Usage limit:** 21 दिसंबर शाम से 23 दिसंबर तक काम रुका रहा।
- **Cloud computer का network:** Razorpay, Google और Cloudflare तक नहीं पहुँचता, इसलिए वे असल में नहीं जँचे।
- **कभी-कभी fail होने वाले tests:** machine बहुत busy हो तो staff sign-in के 2-3 tests कभी-कभार fail हुए। अकेले चलाने पर pass हुए। `parallel_guesses_cannot_pass_the_limit` 31 बार चलाने पर भी fail नहीं हुआ, और उस एक बार की वजह पक्की नहीं मिली।

---

## 8. Findings: जो अभी बाकी या गलत है

मैंने code नहीं बदला, सिर्फ़ लिखा है।

### 8.1 Code में बाकी

| # | क्या | कहाँ दिखेगा |
| :--- | :--- | :--- |
| 1 | गलत दर्ज payment को उल्टा करने का button admin में नहीं है। Server पर यह बना है और tests में pass है | Admin > project > Payments |
| 2 | Balance history में अब भी `Monthly SEO 2026-12` जैसा महीना दिखता है | Panel और admin > Balance > History |
| 3 | बाद के महीनों में रकम बदलने की वजह English में `Bill for 2027-01` लिखी आती है | Project > Amount changes |
| 4 | Store order से बने project का नाम English में `Store order SO-…` रहता है | Projects |
| 5 | Panel में members जोड़ने या invite करने की screen नहीं है | Panel > Organization settings |
| 6 | Failed job को screen से दोबारा चलाने का button नहीं है, command से होता है | Admin > Operations |
| 7 | हिंदी और Arabic website के गलत पते पर English वाला 404 page आता है | Website |
| 8 | Phone number की लंबाई देश के हिसाब से नहीं जँचती, 8 से 15 अंक चलते हैं | Panel > Account |
| 9 | Maintenance mode चालू करते समय admin लिखता है कि website भी बंद होगी। असल में सिर्फ़ client panel और उसका API बंद होते हैं, website के code में इसकी कोई जाँच नहीं है | Admin > Settings > General |
| 10 | Admin > Settings > Tax sample है, वहाँ बदलने से असली 18% नहीं बदलता | Admin > Settings > Tax |

### 8.2 Live करने से पहले ज़रूरी

| # | क्या |
| :--- | :--- |
| 1 | API के `Dockerfile` में Tectonic और fonts नहीं हैं, इसलिए server पर quotation issue और receipt PDF नहीं चलेंगे |
| 2 | `production.yaml` में files रखने की जगह (Cloudflare R2) नहीं लिखी है, इसलिए upload और PDF के लिए यह setup बाकी है |
| 3 | README कहता है कि रोज़ `task billing_autopay` चलाएँ। वह सिर्फ़ rate और auto-pay करता है। Monthly bill, reminder, birthday और सफ़ाई के लिए `task jobs schedule:daily` चाहिए |
| 4 | Scheduled blog post के लिए `task content_due` हर कुछ मिनट में चलाना होगा, और website build में `ARKNOX_API_URL`, `ARKNOX_PANEL_URL` और `CONTENT_DEPLOY_HOOK` देने होंगे |
| 5 | पुराने clients, payments और blog posts नए database में नहीं लाए गए हैं |

### 8.3 README और docs में गलत या अधूरा

| कहाँ | क्या गलत है |
| :--- | :--- |
| `arknox-platform/README.md`, ऊपर की table और run steps | `apps/admin` (port 5174) का ज़िक्र नहीं |
| README, Languages | लिखा है कि mail सिर्फ़ English में है। अब client की mail हिंदी और Arabic में भी जाती है। Staff की mail English ही है। `docs/product.md` में भी यही पुरानी बात है |
| README, Website | लिखा है कि `/blog` और `/store` अभी बनने हैं। दोनों बन चुके हैं |
| README, run steps | Razorpay, SMS, PDF, `ARKNOX_API_URL` और `ARKNOX_PANEL_URL` की settings नहीं लिखीं |
| `docs/specs/jobs.md` और 19 दिसंबर की जाँच-सूची | `cargo loco task …` लिखा है। Repo में यह shortcut set नहीं है, `cargo run -- task …` चलाएँ |
| 19 दिसंबर वाले Doc की जाँच-सूची | पुरानी हो गई है। जैसे वहाँ लिखा है कि reminder और Add money के buttons छिपे रहें, अब वे दिखने चाहिए |

### 8.4 Windows पर

- PDF का default font folder Linux वाला है और environment variable से नहीं बदलता, इसलिए 2.11 वाली config ज़रूरी है।
- `cargo test` Windows पर पूरा pass नहीं होगा, ऐसा code पढ़कर लगता है: PDF वाले tests एक Linux shell script (`tests/fixtures/fake-tectonic`) चलाते हैं। Quotation, receipt और PDF के tests fail हों, तो इसे product का bug न मानें।

---

## 9. आपके फ़ैसले जो बाकी हैं

| # | फ़ैसला | किस पर असर |
| :--- | :--- | :--- |
| 1 | GST, IGST और भारत के बाहर का tax, आपके CA से | हर quotation, receipt और bill में tax अभी sample है |
| 2 | SMS के लिए कौन सा provider | Phone verify असल में तभी चलेगा |
| 3 | Google की client id | Google sign-in |
| 4 | `arknox-monitor` repo जोड़ना | Hosting के 2 रुके हिस्से |
| 5 | `integration` को `main` में कब मिलाना है | आपने अभी मना किया है, इसलिए नहीं मिलाया |
| 6 | बिना wireframe दिखाए बनी screens का look | अपनी testing में देखकर बताएँ क्या बदलना है |

**एक पुराना सवाल अब लागू नहीं है:** task "Arknox: quotation PDF sample with Tectonic" पूछ रहा है कि client का `/q` page बनाऊँ या नहीं। आपने 20 दिसंबर को हाँ कहा था और वह page `integration` में बन चुका है (`apps/panel/src/quote`)। 20 दिसंबर को browser में खोलना, code से accept करना और expired page, तीनों pass हुए थे।

---

## 10. और क्या-क्या generate हुआ

**Code** (`main` के मुकाबले):

| कहाँ | क्या |
| :--- | :--- |
| `arknox-platform/apps/api` | Rust API, 32 नई database migrations, tests |
| `arknox-platform/apps/panel` | Client panel |
| `arknox-platform/apps/admin` | Staff का admin |
| `arknox-platform/apps/web` | Public website, blog और store के साथ |
| `docs/specs` | हर feature के नियम और लिए गए फ़ैसले। सवाल हो तो पहले यहाँ देखें |
| `.github/workflows/ci.yaml` | चारों apps की automatic जाँच |

**Project की files** (chat के project folder में):

| Folder | क्या |
| :--- | :--- |
| `arknox/legacy-20` | 23 दिसंबर की जाँच का नतीजा और screenshots |
| `arknox/half-built-9` | 9 आधी सुविधाओं की जाँच और screenshots |
| `arknox/overnight-screens` | 20 दिसंबर की जाँच, website और Lighthouse के नतीजे |
| `arknox/quotation-sample` | Quotation PDF के 2 नमूने |

---

## 11. कुछ न चले तो

| क्या दिखा | क्या करें |
| :--- | :--- |
| PowerShell `.ps1` चलाने से मना करे | उसी terminal में `Set-ExecutionPolicy -Scope Process Bypass`। असर सिर्फ़ उस terminal पर रहता है |
| API में database connection का error | PostgreSQL चालू करें (2.3)। Windows restart के बाद वह बंद रहता है |
| `CREATE DATABASE` पर permission का error | `config\development.yaml` वाला user database नहीं बना सकता। वही command PostgreSQL के admin user से चलाएँ |
| Mail नहीं आई | Mailpit चालू है? API `--server-and-worker` से चला है? Admin > **Operations** में failed job देखें |
| Panel से बार-बार sign out | Panel और admin अलग browser profile में खोलें (2.8) |
| "That code is wrong or already used." | हर code एक ही बार चलता है। App में नया code आने दें |
| `Too many tries` | सुरक्षा की सीमा है, थोड़ी देर रुकें |
| Quotation issue या PDF पर error | 2.11 जाँचें। API के terminal में "pdf compile failed" वाली line में वजह लिखी होती है |
| Razorpay न दिखे | Project INR में है? API फिर start किया? Admin > **Settings > Payments** में "On · Test mode" है? |
| Razorpay में payment हो गया पर panel में नहीं | Tunnel और webhook जाँचें। Dashboard में webhook का जवाब 200 होना चाहिए |
| Website पर नया content न दिखे | API चालू रखकर `npm run build` फिर चलाएँ |

**Bug मिले तो मुझे ये भेजें:** test का नंबर (जैसे A3), क्या किया, क्या होना था, क्या हुआ, और एक screenshot। API के terminal की लाल line भी copy कर दें, पर key या password वाली line नहीं।
