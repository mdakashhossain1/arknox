<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
{% if approved %}
  <p>{{date}} को हमने आपके बैंक ट्रांसफ़र (रेफ़रेंस <bdi dir="ltr">{{reference | escape}}</bdi>) से <strong>{{amount}}</strong> आपके बैलेंस में जोड़ दिए{% if project %}, <strong>{{project | escape}}</strong> के लिए{% endif %}।</p>
  <p>बैलेंस की रकम से आपके Arknox बिल चुकाए जाते हैं।</p>
{% else %}
  <p>{{date}} को हम <strong>{{amount}}</strong> का बैंक ट्रांसफ़र (रेफ़रेंस <bdi dir="ltr">{{reference | escape}}</bdi>){% if project %}, <strong>{{project | escape}}</strong> के लिए,{% endif %} स्वीकार नहीं कर सके।</p>
  <p>कारण: <bdi>{{reason | escape}}</bdi></p>
  <p>आपके खाते में कुछ नहीं जोड़ा गया। अगर आपको लगता है कि यह गलती है, तो इस मेल का जवाब दें।</p>
{% endif %}
  <p>पूरी जानकारी आपके पैनल में है: <a href="{{link}}">पैनल खोलें</a></p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
