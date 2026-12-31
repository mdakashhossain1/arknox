<html lang="en" dir="ltr">
<body>
  <p>A visitor sent a message through the website contact form.</p>
  <p>Name: <bdi>{{name | escape}}</bdi><br>Email: <bdi>{{email | escape}}</bdi><br>Phone: <bdi>{{phone | escape}}</bdi><br>Service: {{service | escape}}<br>Received: {{received}} UTC</p>
  <p style="white-space:pre-wrap">{{message | escape}}</p>
  <p><a href="{{adminUrl}}/messages?message={{pid}}">Open it in the staff app</a></p>
</body>
</html>
