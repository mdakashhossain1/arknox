नमस्ते {{name}},

यह उन बिलों की याद है जिनका भुगतान अभी बाकी है। रकम में टैक्स शामिल है।
{% for bill in bills %}
- {{bill.project}}: {{bill.title}} - {{bill.amount}}{% if bill.due %}, {% if bill.overdue %}{{bill.due}} से बकाया{% else %}{{bill.due}} तक देय{% endif %}{% endif %}{% endfor %}

आप अपने पैनल में भुगतान कर सकते हैं या बाकी रकम देख सकते हैं:
{{link}}

अगर आप भुगतान कर चुके हैं, तो धन्यवाद, और कृपया इस मेल को अनदेखा करें।

Arknox टीम
