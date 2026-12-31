<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>Our payment provider reported a {% if dispute %}dispute{% else %}refund{% endif %} on your payment of <strong><bdi dir="ltr">{{amount}}</bdi></strong> made on {{date}}.</p>
  <p>Your balance has <strong>not</strong> been changed. Our team will review this and contact you.</p>
  <p>Your balance is in your panel: <a href="{{link}}">Open your balance</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
