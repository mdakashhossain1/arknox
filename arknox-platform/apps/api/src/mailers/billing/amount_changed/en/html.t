<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>On {{date}} the agreed amount for <strong>{{project | escape}}</strong> changed from {{from}} to <strong>{{to}}</strong>.</p>
  <p>The details are in your panel: <a href="{{link}}">Open the project</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
