<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Account Deletion Verification - ArKnox</title>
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
            border-bottom: 2px solid #dc3545;
        }
        .header h1 {
            color: #dc3545;
            margin: 0;
            font-size: 28px;
            font-weight: 700;
        }
        .otp-container {
            background: linear-gradient(135deg, #dc3545, #c82333);
            color: white;
            padding: 20px;
            text-align: center;
            border-radius: 8px;
            margin: 25px 0;
            font-size: 32px;
            font-weight: bold;
            letter-spacing: 8px;
            box-shadow: 0 4px 15px rgba(220, 53, 69, 0.3);
        }
        .warning {
            background-color: #fff3cd;
            border: 1px solid #ffeaa7;
            border-radius: 8px;
            padding: 15px;
            margin: 20px 0;
            color: #856404;
        }
        .danger {
            background-color: #f8d7da;
            border: 1px solid #f5c6cb;
            border-radius: 8px;
            padding: 15px;
            margin: 20px 0;
            color: #721c24;
        }
        .footer {
            text-align: center;
            margin-top: 30px;
            padding-top: 20px;
            border-top: 1px solid #dee2e6;
            color: #6c757d;
            font-size: 14px;
        }
        .security-notice {
            background-color: #d1ecf1;
            border: 1px solid #bee5eb;
            border-radius: 8px;
            padding: 15px;
            margin: 20px 0;
            color: #0c5460;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>⚠️ Account Deletion Verification</h1>
        </div>
        
        <div class="danger">
            <strong>CRITICAL SECURITY NOTICE:</strong> Someone has requested to permanently delete your ArKnox account. This action cannot be undone.
        </div>
        
        <p>If you initiated this request, please use the following One-Time Password (OTP) to verify and complete the account deletion:</p>
        
        <div class="otp-container">
            <?php echo $otp; ?>
        </div>
        
        <div class="warning">
            <strong>⏰ Time Sensitive:</strong> This OTP will expire in <?php echo $expiry_minutes; ?> minutes.
        </div>
        
        <div class="security-notice">
            <strong>🔒 Security Information:</strong>
            <ul style="margin: 10px 0; padding-left: 20px;">
                <li>This OTP is only valid for account deletion</li>
                <li>Never share this OTP with anyone</li>
                <li>ArKnox staff will never ask for your OTP</li>
                <li>If you didn't request this, please secure your account immediately</li>
            </ul>
        </div>
        
        <div class="danger">
            <strong>⚠️ IMPORTANT:</strong> If you did NOT request account deletion:
            <ul style="margin: 10px 0; padding-left: 20px;">
                <li>Do NOT use this OTP</li>
                <li>Change your password immediately</li>
                <li>Contact our support team</li>
                <li>Review your account security settings</li>
            </ul>
        </div>
        
        <p><strong>What happens when you delete your account:</strong></p>
        <ul>
            <li>All your personal data will be permanently removed</li>
            <li>Your profile picture and documents will be deleted</li>
            <li>All project data and history will be lost</li>
            <li>This action cannot be reversed</li>
        </ul>
        
        <div class="footer">
            <p>This is an automated security email from ArKnox.<br>
            If you have any concerns, please contact our support team immediately.</p>
            <p><strong>ArKnox Security Team</strong><br>
            Email: security@arknox.com</p>
        </div>
    </div>
</body>
</html>
