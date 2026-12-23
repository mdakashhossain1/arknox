<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا {{name | escape}}،</p>
  <p>فاتورة <strong>{{project | escape}}</strong> ({{month}}) جاهزة: <strong><bdi dir="ltr">{{amount}}</bdi></strong>.</p>
  <p>يُرجى الدفع قبل {{due}}. إذا كان الدفع التلقائي مفعّلًا، فستُدفع من رصيدك.</p>
  <p>يمكنك الدفع عبر الإنترنت أو بتحويل مصرفي أو من رصيدك في لوحتك: <a href="{{link}}">دفع الفاتورة</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
