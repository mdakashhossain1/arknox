<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا <bdi>{{name | escape}}</bdi>،</p>
  <p>هذا تذكير بالفواتير التي لم تُدفع بعد. تشمل المبالغ الضريبة.</p>
  <ul>
{% for bill in bills %}
    <li><strong><bdi>{{bill.project | escape}}</bdi></strong>: <bdi>{{bill.title | escape}}</bdi> &mdash; <strong><bdi dir="ltr">{{bill.amount}}</bdi></strong>{% if bill.due %}، {% if bill.overdue %}متأخرة منذ {{bill.due}}{% else %}تستحق في {{bill.due}}{% endif %}{% endif %}</li>
{% endfor %}
  </ul>
  <p>يمكنك الدفع أو الاطلاع على المستحقات في لوحتك: <a href="{{link}}">فتح مشاريعك</a></p>
  <p>إذا كنت قد دفعت بالفعل، فشكرًا لك، ويُرجى تجاهل هذه الرسالة.</p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
