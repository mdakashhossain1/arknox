<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते,</p>
  <p>{{inviter | escape}} ({{inviterEmail | escape}}) ने आपको Arknox पर <b>{{organization | escape}}</b> में {% if admin %}एडमिन{% else %}सदस्य{% endif %} के तौर पर बुलाया है।</p>
  <p><a href="{{panelUrl}}/join#{{token}}">न्योता देखें</a></p>
  <p>यह link {{days}} दिन तक चलेगा। अगर आप इन्हें नहीं जानते, तो इस mail को अनदेखा करें। जब तक आप नहीं जुड़ते, कुछ नहीं बदलता।</p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
