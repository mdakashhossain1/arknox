<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا،</p>
  <p>دعاك <bdi>{{inviter | escape}}</bdi> (<bdi dir="ltr">{{inviterEmail | escape}}</bdi>) للانضمام إلى <b><bdi>{{organization | escape}}</bdi></b> في Arknox بصفة {% if admin %}مشرف{% else %}عضو{% endif %}.</p>
  <p><a href="{{panelUrl}}/join#{{token}}">عرض الدعوة</a></p>
  <p>يعمل الرابط لمدة {{days}} أيام. إذا كنت لا تعرف هذا الشخص، فتجاهل هذه الرسالة. لا يتغيّر شيء قبل انضمامك.</p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
