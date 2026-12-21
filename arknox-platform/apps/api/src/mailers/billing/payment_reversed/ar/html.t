<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا {{name | escape}}،</p>
  <p>في {{date}} أُلغيت دفعة بقيمة <strong><bdi dir="ltr">{{amount}}</bdi></strong> ({{method | escape}}) لمشروع <strong>{{project | escape}}</strong>، ولم تعد تُحتسب للمشروع.</p>
  <p>تجد المبلغ المستحق الآن في لوحتك: <a href="{{link}}">فتح المشروع</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
