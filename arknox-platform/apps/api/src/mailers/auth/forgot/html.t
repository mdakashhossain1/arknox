<html>

<body>
  Hey{% if name %} {{name}}{% endif %},
  Forgot your password? No worries! You can reset it by clicking the link below:
  <a href="{{panelUrl}}/reset-password#{{resetToken}}">Reset Your Password</a>
  If you didn't request a password reset, please ignore this email.
  Best regards,<br>The Arknox Team</br>
</body>

</html>
