Hello {{name}},

A new project has been set up for you on {{date}}: {{project}}.

Total: {{total}}
{% if schedule %}
Payment schedule:
{% for row in schedule %}- {{row.title}}: {{row.amount}}, {% if row.paid %}paid{% elif row.due %}due on {{row.due}}{% else %}date to be set{% endif %}
{% endfor %}{% endif %}{% if rest %}
Not scheduled yet: {{rest}}. We will set a date for this part.
{% endif %}{% if tax %}
These amounts are before tax ({{tax}}), which is added when you pay.
{% endif %}
The project and its payments are in your panel:
{{link}}

The Arknox Team
