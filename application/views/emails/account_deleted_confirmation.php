<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Account Deleted - ArKnox</title>
    <style>
        body {
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            line-height: 1.6;
            color: #333;
            max-width: 600px;
            margin: 0 auto;
            padding: 20px;
            background-color: #f8f9fa;
        }
        .container {
            background-color: #ffffff;
            border-radius: 10px;
            padding: 30px;
            box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
        }
        .header {
            text-align: center;
            margin-bottom: 30px;
            padding-bottom: 20px;
            border-bottom: 2px solid #6c757d;
        }
        .header h1 {
            color: #6c757d;
            margin: 0;
            font-size: 28px;
            font-weight: 700;
        }
        .confirmation-box {
            background: linear-gradient(135deg, #6c757d, #5a6268);
            color: white;
            padding: 25px;
            text-align: center;
            border-radius: 8px;
            margin: 25px 0;
            box-shadow: 0 4px 15px rgba(108, 117, 125, 0.3);
        }
        .info-box {
            background-color: #d1ecf1;
            border: 1px solid #bee5eb;
            border-radius: 8px;
            padding: 20px;
            margin: 20px 0;
            color: #0c5460;
        }
        .footer {
            text-align: center;
            margin-top: 30px;
            padding-top: 20px;
            border-top: 1px solid #dee2e6;
            color: #6c757d;
            font-size: 14px;
        }
        .deleted-items {
            background-color: #f8f9fa;
            border-radius: 8px;
            padding: 20px;
            margin: 20px 0;
        }
        .contact-info {
            background-color: #e2e3e5;
            border-radius: 8px;
            padding: 15px;
            margin: 20px 0;
            text-align: center;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>✅ Account Successfully Deleted</h1>
        </div>
        
        <p>Dear <?php echo $first_name; ?>,</p>
        
        <div class="confirmation-box">
            <h2 style="margin: 0 0 10px 0;">Account Deletion Completed</h2>
            <p style="margin: 0; font-size: 16px;">Your ArKnox account has been permanently deleted on<br>
            <strong><?php echo $deletion_date; ?></strong></p>
        </div>
        
        <div class="info-box">
            <h3 style="margin-top: 0;">What has been deleted:</h3>
            <div class="deleted-items">
                <ul style="margin: 0; padding-left: 20px;">
                    <li>✅ Personal profile information</li>
                    <li>✅ Profile picture and uploaded documents</li>
                    <li>✅ Project history and data</li>
                    <li>✅ Payment records and transaction history</li>
                    <li>✅ Account preferences and settings</li>
                    <li>✅ All associated files and documents</li>
                </ul>
            </div>
        </div>
        
        <p><strong>Important Information:</strong></p>
        <ul>
            <li>This deletion is permanent and cannot be reversed</li>
            <li>You will no longer receive any communications from ArKnox</li>
            <li>Any active projects or services have been terminated</li>
            <li>If you had any pending payments, please contact support</li>
        </ul>
        
        <div class="contact-info">
            <h4 style="margin-top: 0;">Need to create a new account?</h4>
            <p style="margin-bottom: 0;">You can register again at any time by visiting our website:<br>
            <strong>www.arknox.com</strong></p>
        </div>
        
        <p>We're sorry to see you go! If you have any feedback about your experience with ArKnox, we'd love to hear from you.</p>
        
        <div class="footer">
            <p>Thank you for being part of the ArKnox community.</p>
            <p><strong>The ArKnox Team</strong><br>
            Website: www.arknox.com<br>
            Email: support@arknox.com</p>
            
            <p style="margin-top: 20px; font-size: 12px; color: #adb5bd;">
                This is an automated confirmation email. Please do not reply to this message.
            </p>
        </div>
    </div>
</body>
</html>
