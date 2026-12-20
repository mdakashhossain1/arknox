<html lang="en" dir="ltr">

<body>
  <p>Hello{% if name %} {{name | escape}}{% endif %},</p>
  <p>Reset your Arknox password with the link below:</p>
  <p><a href="{{panelUrl}}/reset-password#{{resetToken}}">Reset your password</a></p>
  <p>If you did not ask for this, ignore this email. Your password stays the same.</p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
