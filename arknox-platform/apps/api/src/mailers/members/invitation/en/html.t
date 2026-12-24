<html lang="en" dir="ltr">

<body>
  <p>Hello,</p>
  <p>{{inviter | escape}} ({{inviterEmail | escape}}) invited you to join <b>{{organization | escape}}</b> on Arknox as {% if admin %}an admin{% else %}a member{% endif %}.</p>
  <p><a href="{{panelUrl}}/join#{{token}}">See the invitation</a></p>
  <p>The link works for {{days}} days. If you do not know this person, ignore this email. Nothing changes until you join.</p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
