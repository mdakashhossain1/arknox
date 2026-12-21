<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p>{{date}} को <strong>{{project | escape}}</strong> के लिए हमें <strong>{{amount}}</strong> मिल गए हैं।</p>
  <p>भुगतान का तरीका: {{method | escape}}</p>
  <p>धन्यवाद। रसीद और बाकी रकम आपके पैनल में है: <a href="{{link}}">प्रोजेक्ट खोलें</a></p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
