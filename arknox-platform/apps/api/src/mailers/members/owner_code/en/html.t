<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>You asked to make <b>{{person | escape}}</b> an owner of <b>{{organization | escape}}</b>. An owner can do everything, including removing you. To confirm, enter this code in the panel:</p>
  <p style="font-size:24px;font-weight:bold;letter-spacing:4px">{{code}}</p>
  <p>The code works for {{minutes}} minutes. If you did not ask for this, do not share the code and change your password.</p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
