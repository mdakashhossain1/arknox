<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>A new project has been set up for you on {{date}}: <strong>{{project | escape}}</strong>.</p>
  <p>Total: <strong>{{total}}</strong></p>
{% if schedule %}  <p>Payment schedule:</p>
  <ul>
{% for row in schedule %}    <li>{{row.title | escape}}: {{row.amount}}, {% if row.paid %}paid{% elif row.due %}due on {{row.due}}{% else %}date to be set{% endif %}</li>
{% endfor %}  </ul>
{% endif %}{% if rest %}  <p>Not scheduled yet: {{rest}}. We will set a date for this part.</p>
{% endif %}{% if tax %}  <p>These amounts are before tax ({{tax}}), which is added when you pay.</p>
{% endif %}  <p>The project and its payments are in your panel: <a href="{{link}}">Open the project</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
