<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا <bdi>{{name | escape}}</bdi>،</p>
{% if approved %}
  <p>في {{date}} أضفنا <strong><bdi dir="ltr">{{amount}}</bdi></strong> من تحويلك المصرفي (المرجع <bdi dir="ltr">{{reference | escape}}</bdi>) إلى رصيدك{% if project %} مقابل <strong><bdi>{{project | escape}}</bdi></strong>{% endif %}.</p>
  <p>يُستخدم رصيدك لدفع فواتير Arknox.</p>
{% else %}
  <p>في {{date}} لم نتمكن من قبول التحويل المصرفي بمبلغ <strong><bdi dir="ltr">{{amount}}</bdi></strong> (المرجع <bdi dir="ltr">{{reference | escape}}</bdi>){% if project %} مقابل <strong><bdi>{{project | escape}}</bdi></strong>{% endif %}.</p>
  <p>السبب: <bdi>{{reason | escape}}</bdi></p>
  <p>لم يُضف أي مبلغ إلى حسابك. إذا كنت ترى أن هذا خطأ، فردّ على هذه الرسالة.</p>
{% endif %}
  <p>التفاصيل في لوحتك: <a href="{{link}}">فتح اللوحة</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
