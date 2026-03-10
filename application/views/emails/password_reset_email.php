<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Password Reset OTP</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            background-color: #f4f4f4;
            margin: 0;
            padding: 0;
        }
        .container {
            width: 100%;
            max-width: 600px;
            margin: 50px auto;
            background-color: #ffffff;
            padding: 20px;
            text-align: center;
            border-radius: 15px;
            box-shadow: 0 6px 20px rgba(0,0,0,0.08);
            overflow: hidden;
        }
        .header {
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            padding: 30px 20px;
            border-radius: 12px 12px 0 0;
            margin: -20px -20px 20px;
            position: relative;
            overflow: hidden;
        }

        .header::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: url('data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><pattern id="grain" width="100" height="100" patternUnits="userSpaceOnUse"><circle cx="25" cy="25" r="1" fill="rgba(255,255,255,0.1)"/><circle cx="75" cy="75" r="1" fill="rgba(255,255,255,0.1)"/></pattern></defs><rect width="100" height="100" fill="url(%23grain)"/></svg>');
            opacity: 0.1;
        }

        .header h1 {
            position: relative;
            z-index: 1;
            margin: 0;
            font-size: 28px;
            font-weight: 600;
        }
        .otp-container {
            background: linear-gradient(135deg, #f8f9fc 0%, #e3e6f0 100%);
            padding: 25px;
            border-radius: 12px;
            margin: 30px 0;
            font-size: 32px;
            letter-spacing: 8px;
            font-weight: bold;
            color: #F25C05;
            border: 2px solid #F25C05;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.1);
        }
        .footer {
            margin-top: 30px;
            font-size: 12px;
            color: #777;
        }
        .warning {
            color: #e74a3b;
            font-size: 14px;
            margin-top: 20px;
            background-color: #fdf2f2;
            padding: 15px;
            border-radius: 8px;
            border-left: 4px solid #e74a3b;
        }

        .icon {
            font-size: 20px;
            margin-right: 8px;
            display: inline-block;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1><span class="icon">🔐</span>Password Reset Request</h1>
        </div>
        
        <p>You have requested to reset your password. Please use the following One-Time Password (OTP) to verify your identity:</p>
        
        <div class="otp-container">
            <?php echo $otp; ?>
        </div>
        
        <p>This OTP will expire in <?php echo $expiry_minutes; ?> minutes.</p>
        
        <p>If you did not request a password reset, please ignore this email or contact support if you have concerns.</p>
        
        <div class="warning">
            <span class="icon">⚠️</span><strong>IMPORTANT:</strong> Never share this OTP with anyone. ArKnox will never ask for your OTP via phone or email.
        </div>
        
        <div class="footer">
            <p>&copy; <?php echo date('Y'); ?> ArKnox. All rights reserved.</p>
            <p>This is an automated email, please do not reply to this message.</p>
        </div>
    </div>
</body>
</html>
