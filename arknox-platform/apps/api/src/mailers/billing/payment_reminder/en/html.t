<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>This is a reminder of the bills still to pay. Amounts include tax.</p>
  <ul>
{% for bill in bills %}
    <li><strong>{{bill.project | escape}}</strong>: {{bill.title | escape}} &mdash; <strong>{{bill.amount}}</strong>{% if bill.due %}, {% if bill.overdue %}overdue since {{bill.due}}{% else %}due on {{bill.due}}{% endif %}{% endif %}</li>
{% endfor %}
  </ul>
  <p>You can pay, or see what is due, in your panel: <a href="{{link}}">Open your projects</a></p>
  <p>If you have already paid, thank you, and please ignore this mail.</p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
