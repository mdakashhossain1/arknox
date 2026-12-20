<html lang="hi" dir="ltr">

<body>
  <p>नमस्ते{% if name %} {{name | escape}}{% endif %},</p>
  <p>नीचे दिए link से अपना Arknox password बदलें:</p>
  <p><a href="{{panelUrl}}/reset-password#{{resetToken}}">password बदलें</a></p>
  <p>अगर आपने यह नहीं माँगा था, तो इस mail को अनदेखा करें। आपका password नहीं बदलेगा।</p>
  <p>धन्यवाद,<br>Arknox टीम</p>
</body>

</html>
