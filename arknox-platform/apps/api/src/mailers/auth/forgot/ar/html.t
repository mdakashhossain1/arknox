<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا{% if name %} <bdi>{{name | escape}}</bdi>{% endif %}،</p>
  <p>أعد تعيين كلمة مرور Arknox من الرابط أدناه:</p>
  <p><a href="{{panelUrl}}/reset-password#{{resetToken}}">إعادة تعيين كلمة المرور</a></p>
  <p>إذا لم تطلب ذلك، فتجاهل هذه الرسالة ولن تتغيّر كلمة مرورك.</p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
