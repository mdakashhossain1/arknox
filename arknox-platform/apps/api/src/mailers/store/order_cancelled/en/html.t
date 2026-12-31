<html lang="en" dir="ltr">

<body>
  <p>Hello {{name | escape}},</p>
  <p>On {{date}} your order <strong><bdi dir="ltr">{{number | escape}}</bdi></strong> was cancelled.</p>
  <p>If you had paid anything, it stays in your Arknox balance and you can use it on another project or service. We do not refund payments.</p>
  <p>The order is in your panel: <a href="{{link}}">Open the order</a></p>
  <p>Best regards,<br>The Arknox Team</p>
</body>

</html>
