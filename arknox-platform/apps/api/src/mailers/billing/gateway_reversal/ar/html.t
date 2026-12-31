<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا <bdi>{{name | escape}}</bdi>،</p>
  <p>أبلغنا مزود الدفع عن {% if dispute %}نزاع{% else %}استرداد{% endif %} على دفعتك البالغة <strong><bdi dir="ltr">{{amount}}</bdi></strong> بتاريخ {{date}}.</p>
  <p><strong>لم يتغير</strong> رصيدك. سيراجع فريقنا الأمر ويتواصل معك.</p>
  <p>رصيدك في لوحتك: <a href="{{link}}">فتح الرصيد</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
