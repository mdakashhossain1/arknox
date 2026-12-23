<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p>{{date}} के आपके ऑर्डर <strong>{{number}}</strong> के लिए धन्यवाद।</p>
  <ul>
{% for item in items %}    <li>{{item.title | escape}}: {{item.price}}</li>
{% endfor %}  </ul>
  <p>टैक्स से पहले: {{subtotal}}। टैक्स सहित कुल: <strong>{{total}}</strong>।</p>
{% if paid %}  <p>भुगतान हो गया है। आपके डाउनलोड और रसीद पैनल में तैयार हैं: <a href="{{link}}">ऑर्डर खोलें</a></p>
{% else %}  <p>यह भुगतान का इंतज़ार कर रहा है। आप पैनल में ऑनलाइन, बैंक ट्रांसफ़र से या बैलेंस से भुगतान कर सकते हैं: <a href="{{link}}">ऑर्डर का भुगतान करें</a></p>
{% endif %}  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
