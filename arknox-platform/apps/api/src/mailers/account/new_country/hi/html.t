<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p>किसी ने आपके Arknox account में ऐसे देश से sign-in किया है जहाँ से यह पहले इस्तेमाल नहीं हुआ था।</p>
  <p>देश: {{country | escape}}{% if device %}<br>Device: <bdi>{{device | escape}}</bdi>{% endif %}<br>समय: {{date}}, {{time}} UTC</p>
  <p>अगर यह आप थे, तो कुछ करने की ज़रूरत नहीं है।</p>
  <p>अगर यह आप नहीं थे, तो अभी <a href="{{panelUrl}}/forgot-password">नया password रखें</a>। इससे सभी खुले session बंद हो जाते हैं।</p>
  <p><a href="{{panelUrl}}/account" style="display:inline-block;padding:10px 20px;border-radius:8px;background:#1f2937;color:#ffffff;text-decoration:none">अपना account खोलें</a></p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
