<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
{% if approved %}
  <p>On {{date}} we added <strong>{{amount}}</strong> from your bank transfer (reference <bdi dir="ltr">{{reference | escape}}</bdi>) to your balance{% if project %} for <strong>{{project | escape}}</strong>{% endif %}.</p>
  <p>Money in your balance pays your Arknox bills.</p>
{% else %}
  <p>On {{date}} we could not accept the bank transfer of <strong>{{amount}}</strong> (reference <bdi dir="ltr">{{reference | escape}}</bdi>){% if project %} for <strong>{{project | escape}}</strong>{% endif %}.</p>
  <p>Reason: <bdi>{{reason | escape}}</bdi></p>
  <p>Nothing was added to your account. If you think this is a mistake, reply to this mail.</p>
{% endif %}
  <p>The details are in your panel: <a href="{{link}}">Open your panel</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
