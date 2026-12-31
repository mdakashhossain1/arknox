<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p>हमारे भुगतान प्रदाता ने {{date}} को किए गए आपके <strong><bdi dir="ltr">{{amount}}</bdi></strong> के भुगतान पर {% if dispute %}विवाद{% else %}रिफ़ंड{% endif %} की सूचना दी है।</p>
  <p>आपका बैलेंस <strong>बदला नहीं गया</strong> है। हमारी टीम इसकी समीक्षा करेगी और आपसे संपर्क करेगी।</p>
  <p>आपका बैलेंस पैनल में है: <a href="{{link}}">बैलेंस खोलें</a></p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
