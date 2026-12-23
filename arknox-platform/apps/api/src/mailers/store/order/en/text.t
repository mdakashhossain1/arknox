Hello {{name}},

Thank you for your order {{number}} of {{date}}.
{% for item in items %}
- {{item.title}}: {{item.price}}{% endfor %}

Before tax: {{subtotal}}. Total with tax: {{total}}.

{% if paid %}It is paid. Your downloads and the receipt are ready in your panel:{% else %}It is waiting for payment. You can pay online, by bank transfer or from your balance in your panel:{% endif %}
{{link}}

The Arknox Team
