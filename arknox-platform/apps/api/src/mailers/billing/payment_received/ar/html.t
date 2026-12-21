<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا {{name | escape}}،</p>
  <p>في {{date}} استلمنا <strong><bdi dir="ltr">{{amount}}</bdi></strong> مقابل <strong>{{project | escape}}</strong>.</p>
  <p>طريقة الدفع: {{method | escape}}</p>
  <p>شكرًا لك. تجد الإيصال والمبلغ المتبقي في لوحتك: <a href="{{link}}">فتح المشروع</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
