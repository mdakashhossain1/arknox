<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>On {{date}} we received <strong>{{amount}}</strong> for <strong>{{project | escape}}</strong>.</p>
  <p>Paid by: {{method | escape}}</p>
  <p>Thank you. The receipt and what is still due are in your panel: <a href="{{link}}">Open the project</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
