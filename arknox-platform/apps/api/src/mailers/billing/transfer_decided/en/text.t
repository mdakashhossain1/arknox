Hello {{name}},
{% if approved %}
On {{date}} we added {{amount}} from your bank transfer (reference {{reference}}) to your balance{% if project %} for {{project}}{% endif %}.

Money in your balance pays your Arknox bills.
{% else %}
On {{date}} we could not accept the bank transfer of {{amount}} (reference {{reference}}){% if project %} for {{project}}{% endif %}.

Reason: {{reason}}

Nothing was added to your account. If you think this is a mistake, reply to this mail.
{% endif %}
The details are in your panel:
{{link}}

The Arknox Team
