<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Your SEO bill</title>
</head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333; margin: 0; padding: 0; background: #f4f5f7;">
<div style="max-width: 600px; margin: 40px auto; background: #ffffff; border-radius: 15px; overflow: hidden; box-shadow: 0 6px 20px rgba(0,0,0,0.08);">
    <div style="background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%); color: #ffffff; padding: 28px 20px; text-align: center;">
        <h1 style="margin: 0; font-size: 24px; font-weight: 600;">Your SEO bill is ready</h1>
    </div>
    <div style="padding: 24px; background: #f8f9fc;">
        <p>Hello <?= html_escape($user_name) ?>,</p>
        <p>Your bill for <strong><?= html_escape($label) ?></strong> is ready.</p>
        <table style="width: 100%; border-collapse: collapse; background: #ffffff; border-radius: 10px;">
            <tr><td style="padding: 10px 14px; color: #666;">Amount</td><td style="padding: 10px 14px; text-align: right;"><strong>&#8377;<?= html_escape($amount) ?></strong> <?= $gst_note ? '+ ' . html_escape($gst_note) : '' ?></td></tr>
            <tr><td style="padding: 10px 14px; color: #666;">Pay by</td><td style="padding: 10px 14px; text-align: right;"><?= html_escape($due_date) ?></td></tr>
        </table>
        <p style="text-align: center; margin: 26px 0;">
            <a href="<?= html_escape($pay_url) ?>" style="background: #F25C05; color: #ffffff; padding: 12px 28px; border-radius: 8px; text-decoration: none; font-weight: 600;">Pay now</a>
        </p>
        <p style="font-size: 13px; color: #666;">After you pay, the invoice is emailed to you and stays available under Completed Payments.</p>
    </div>
    <div style="text-align: center; padding: 18px; font-size: 12px; color: #666;">ArKnox</div>
</div>
</body>
</html>
