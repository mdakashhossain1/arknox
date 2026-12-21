Hello {{name}},

This is a reminder of the bills still to pay. Amounts include tax.
{% for bill in bills %}
- {{bill.project}}: {{bill.title}} - {{bill.amount}}{% if bill.due %}, {% if bill.overdue %}overdue since {{bill.due}}{% else %}due on {{bill.due}}{% endif %}{% endif %}{% endfor %}

You can pay, or see what is due, in your panel:
{{link}}

If you have already paid, thank you, and please ignore this mail.

The Arknox Team
