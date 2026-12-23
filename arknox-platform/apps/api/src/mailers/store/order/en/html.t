<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>Thank you for your order <strong>{{number}}</strong> of {{date}}.</p>
  <ul>
{% for item in items %}    <li>{{item.title | escape}}: {{item.price}}</li>
{% endfor %}  </ul>
  <p>Before tax: {{subtotal}}. Total with tax: <strong>{{total}}</strong>.</p>
{% if paid %}  <p>It is paid. Your downloads and the receipt are ready in your panel: <a href="{{link}}">Open the order</a></p>
{% else %}  <p>It is waiting for payment. You can pay online, by bank transfer or from your balance in your panel: <a href="{{link}}">Pay the order</a></p>
{% endif %}  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
