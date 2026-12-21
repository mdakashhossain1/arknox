<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>On {{date}} a payment of <strong>{{amount}}</strong> ({{method | escape}}) for <strong>{{project | escape}}</strong> was reversed. It no longer counts towards the project.</p>
  <p>What is due now is in your panel: <a href="{{link}}">Open the project</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
