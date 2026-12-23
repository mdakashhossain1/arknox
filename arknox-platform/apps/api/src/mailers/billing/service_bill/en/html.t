<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>Your bill for <strong>{{project | escape}}</strong> ({{month}}) is ready: <strong>{{amount}}</strong>.</p>
  <p>Please pay by {{due}}. If auto-pay is on, it is paid from your balance.</p>
  <p>You can pay online, by bank transfer or from your balance in your panel: <a href="{{link}}">Pay the bill</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
