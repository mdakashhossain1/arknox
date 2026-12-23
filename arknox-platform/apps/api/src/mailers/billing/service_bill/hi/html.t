<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p><strong>{{project | escape}}</strong> ({{month}}) का बिल तैयार है: <strong>{{amount}}</strong>।</p>
  <p>कृपया {{due}} तक भुगतान करें। अगर ऑटो-पे चालू है, तो यह आपके बैलेंस से चुकाया जाएगा।</p>
  <p>आप अपने पैनल में ऑनलाइन, बैंक ट्रांसफ़र से या बैलेंस से भुगतान कर सकते हैं: <a href="{{link}}">बिल चुकाएँ</a></p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
