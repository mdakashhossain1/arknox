<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا <bdi>{{name | escape}}</bdi>،</p>
  <p>شكرًا لطلبك <strong><bdi dir="ltr">{{number}}</bdi></strong> بتاريخ {{date}}.</p>
  <ul>
{% for item in items %}    <li><bdi>{{item.title | escape}}</bdi>: <bdi dir="ltr">{{item.price}}</bdi></li>
{% endfor %}  </ul>
  <p>قبل الضريبة: <bdi dir="ltr">{{subtotal}}</bdi>. الإجمالي مع الضريبة: <strong><bdi dir="ltr">{{total}}</bdi></strong>.</p>
{% if paid %}  <p>تم الدفع. التنزيلات والإيصال جاهزة في لوحتك: <a href="{{link}}">فتح الطلب</a></p>
{% else %}  <p>الطلب بانتظار الدفع. يمكنك الدفع عبر الإنترنت أو بتحويل مصرفي أو من رصيدك في لوحتك: <a href="{{link}}">دفع الطلب</a></p>
{% endif %}  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
