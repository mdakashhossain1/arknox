<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا <bdi>{{name | escape}}</bdi>،</p>
  <p>أُنشئ لك مشروع جديد في {{date}}: <strong><bdi>{{project | escape}}</bdi></strong>.</p>
  <p>الإجمالي: <strong><bdi dir="ltr">{{total}}</bdi></strong></p>
{% if schedule %}  <p>جدول الدفعات:</p>
  <ul>
{% for row in schedule %}    <li><bdi>{{row.title | escape}}</bdi>: <bdi dir="ltr">{{row.amount}}</bdi>، {% if row.paid %}مدفوعة{% elif row.due %}تستحق في {{row.due}}{% else %}لم يُحدَّد موعدها بعد{% endif %}</li>
{% endfor %}  </ul>
{% endif %}{% if rest %}  <p>غير مجدول بعد: <bdi dir="ltr">{{rest}}</bdi>. سنحدّد موعدًا لهذا الجزء لاحقًا.</p>
{% endif %}{% if tax %}  <p>هذه المبالغ قبل الضريبة (<bdi dir="ltr">{{tax}}</bdi>)، وتُضاف الضريبة عند الدفع.</p>
{% endif %}  <p>تجد المشروع ودفعاته في لوحتك: <a href="{{link}}">فتح المشروع</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
