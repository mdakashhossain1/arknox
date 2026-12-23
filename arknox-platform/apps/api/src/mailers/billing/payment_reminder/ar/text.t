مرحبًا ⁨{{name}}⁩،

هذا تذكير بالفواتير التي لم تُدفع بعد. تشمل المبالغ الضريبة.
{% for bill in bills %}
- ⁨{{bill.project}}⁩: ⁨{{bill.title}}⁩ - {{bill.amount}}{% if bill.due %}، {% if bill.overdue %}متأخرة منذ {{bill.due}}{% else %}تستحق في {{bill.due}}{% endif %}{% endif %}{% endfor %}

يمكنك الدفع أو الاطلاع على المستحقات في لوحتك:
{{link}}

إذا كنت قد دفعت بالفعل، فشكرًا لك، ويُرجى تجاهل هذه الرسالة.

فريق Arknox
