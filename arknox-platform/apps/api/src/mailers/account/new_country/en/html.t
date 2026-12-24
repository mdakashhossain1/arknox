<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>Someone signed in to your Arknox account from a country it was not used in before.</p>
  <p>Country: {{country | escape}}{% if device %}<br>Device: <bdi>{{device | escape}}</bdi>{% endif %}<br>Time: {{date}}, {{time}} UTC</p>
  <p>If this was you, there is nothing to do.</p>
  <p>If this was not you, <a href="{{panelUrl}}/forgot-password">set a new password</a> now. It ends every open session.</p>
  <p><a href="{{panelUrl}}/account" style="display:inline-block;padding:10px 20px;border-radius:8px;background:#1f2937;color:#ffffff;text-decoration:none">Open your account</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
