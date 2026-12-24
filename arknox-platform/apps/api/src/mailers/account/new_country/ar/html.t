<html lang="ar" dir="rtl">

<body dir="rtl">
  <p>مرحبًا <bdi>{{name | escape}}</bdi>،</p>
  <p>سجّل شخص ما الدخول إلى حسابك في Arknox من بلد لم يُستخدم فيه الحساب من قبل.</p>
  <p>البلد: {{country | escape}}{% if device %}<br>الجهاز: <bdi>{{device | escape}}</bdi>{% endif %}<br>الوقت: {{date}}، {{time}} UTC</p>
  <p>إذا كنت أنت من فعل ذلك، فلا يلزمك شيء.</p>
  <p>إذا لم تكن أنت، ف<a href="{{panelUrl}}/forgot-password">عيّن كلمة مرور جديدة</a> الآن. سينهي ذلك كل الجلسات المفتوحة.</p>
  <p><a href="{{panelUrl}}/account" style="display:inline-block;padding:10px 20px;border-radius:8px;background:#1f2937;color:#ffffff;text-decoration:none">افتح حسابك</a></p>
  <p>مع التحية،<br>فريق Arknox</p>
</body>

</html>
