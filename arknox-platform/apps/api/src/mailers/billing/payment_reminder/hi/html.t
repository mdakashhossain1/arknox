<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते {{name | escape}},</p>
  <p>यह उन बिलों की याद है जिनका भुगतान अभी बाकी है। रकम में टैक्स शामिल है।</p>
  <ul>
{% for bill in bills %}
    <li><strong>{{bill.project | escape}}</strong>: {{bill.title | escape}} &mdash; <strong>{{bill.amount}}</strong>{% if bill.due %}, {% if bill.overdue %}{{bill.due}} से बकाया{% else %}{{bill.due}} तक देय{% endif %}{% endif %}</li>
{% endfor %}
  </ul>
  <p>आप अपने पैनल में भुगतान कर सकते हैं या बाकी रकम देख सकते हैं: <a href="{{link}}">अपने प्रोजेक्ट खोलें</a></p>
  <p>अगर आप भुगतान कर चुके हैं, तो धन्यवाद, और कृपया इस मेल को अनदेखा करें।</p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
