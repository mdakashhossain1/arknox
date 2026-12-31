const PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex, nofollow">
<title>Arknox is being upgraded</title>
</head>
<body>
<main>
<h1>Arknox is being upgraded</h1>
<p>We will be back soon.</p>
<p lang="hi">Arknox का अपग्रेड हो रहा है। हम जल्द वापस आएँगे।</p>
<p>Contact: <a href="mailto:support@arknox.in">support@arknox.in</a></p>
</main>
</body>
</html>
`;

export default {
  fetch(): Response {
    return new Response(PAGE, {
      status: 503,
      headers: {
        "content-type": "text/html; charset=utf-8",
        "retry-after": "3600",
        "cache-control": "no-store",
        "x-robots-tag": "noindex, nofollow",
        "content-security-policy": "default-src 'none'; frame-ancestors 'none'",
        "x-content-type-options": "nosniff",
      },
    });
  },
};
