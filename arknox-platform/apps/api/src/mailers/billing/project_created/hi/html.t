<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p>{{date}} को आपके लिए एक नया प्रोजेक्ट बनाया गया है: <strong>{{project | escape}}</strong>।</p>
  <p>कुल रकम: <strong>{{total}}</strong></p>
{% if schedule %}  <p>भुगतान की किस्तें:</p>
  <ul>
{% for row in schedule %}    <li>{{row.title | escape}}: {{row.amount}}, {% if row.paid %}भुगतान हो गया{% elif row.due %}{{row.due}} तक देना है{% else %}तारीख़ अभी तय नहीं{% endif %}</li>
{% endfor %}  </ul>
{% endif %}{% if rest %}  <p>अभी तय नहीं: {{rest}}। इस हिस्से की तारीख़ हम बाद में तय करेंगे।</p>
{% endif %}{% if tax %}  <p>ये रकमें टैक्स ({{tax}}) के बिना हैं; टैक्स भुगतान के समय जोड़ा जाएगा।</p>
{% endif %}  <p>प्रोजेक्ट और उसके भुगतान आपके पैनल में हैं: <a href="{{link}}">प्रोजेक्ट खोलें</a></p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
