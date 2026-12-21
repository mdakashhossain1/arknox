مرحبًا ⁨{{name}}⁩،

أُنشئ لك مشروع جديد في {{date}}: ⁨{{project}}⁩.

الإجمالي: {{total}}
{% if schedule %}
جدول الدفعات:
{% for row in schedule %}- ⁨{{row.title}}⁩: {{row.amount}}، {% if row.paid %}مدفوعة{% elif row.due %}تستحق في {{row.due}}{% else %}لم يُحدَّد موعدها بعد{% endif %}
{% endfor %}{% endif %}{% if rest %}
غير مجدول بعد: {{rest}}. سنحدّد موعدًا لهذا الجزء لاحقًا.
{% endif %}{% if tax %}
هذه المبالغ قبل الضريبة ({{tax}})، وتُضاف الضريبة عند الدفع.
{% endif %}
تجد المشروع ودفعاته في لوحتك:
{{link}}

فريق Arknox
