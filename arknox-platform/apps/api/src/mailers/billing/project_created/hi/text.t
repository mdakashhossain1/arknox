नमस्ते {{name}},

{{date}} को आपके लिए एक नया प्रोजेक्ट बनाया गया है: {{project}}।

कुल रकम: {{total}}
{% if schedule %}
भुगतान की किस्तें:
{% for row in schedule %}- {{row.title}}: {{row.amount}}, {% if row.paid %}भुगतान हो गया{% elif row.due %}{{row.due}} तक देना है{% else %}तारीख़ अभी तय नहीं{% endif %}
{% endfor %}{% endif %}{% if rest %}
अभी तय नहीं: {{rest}}। इस हिस्से की तारीख़ हम बाद में तय करेंगे।
{% endif %}{% if tax %}
ये रकमें टैक्स ({{tax}}) के बिना हैं; टैक्स भुगतान के समय जोड़ा जाएगा।
{% endif %}
प्रोजेक्ट और उसके भुगतान आपके पैनल में हैं:
{{link}}

Arknox टीम
