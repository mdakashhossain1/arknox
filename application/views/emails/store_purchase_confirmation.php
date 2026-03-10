<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Purchase Confirmation</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            line-height: 1.6;
            color: #333;
            max-width: 600px;
            margin: 0 auto;
            padding: 20px;
            background-color: #f4f4f4;
        }
        .container {
            background-color: #ffffff;
            padding: 30px;
            border-radius: 10px;
            box-shadow: 0 0 10px rgba(0,0,0,0.1);
        }
        .header {
            text-align: center;
            border-bottom: 2px solid #F25C05;
            padding-bottom: 20px;
            margin-bottom: 30px;
        }
        .header h1 {
            color: #F25C05;
            margin: 0;
            font-size: 28px;
        }
        .content {
            margin-bottom: 30px;
        }
        .order-details {
            background-color: #f8f9fa;
            padding: 20px;
            border-radius: 5px;
            margin: 20px 0;
        }
        .order-details h3 {
            color: #F25C05;
            margin-top: 0;
        }
        .detail-row {
            display: flex;
            justify-content: space-between;
            margin-bottom: 10px;
            padding-bottom: 5px;
            border-bottom: 1px solid #eee;
        }
        .detail-label {
            font-weight: bold;
            color: #555;
        }
        .detail-value {
            color: #333;
        }
        .download-section {
            background-color: #e8f5e8;
            padding: 20px;
            border-radius: 5px;
            border-left: 4px solid #28a745;
            margin: 20px 0;
        }
        .download-section h3 {
            color: #28a745;
            margin-top: 0;
        }
        .btn {
            display: inline-block;
            padding: 12px 25px;
            background-color: #F25C05;
            color: white;
            text-decoration: none;
            border-radius: 5px;
            font-weight: bold;
            margin: 10px 5px;
        }
        .btn:hover {
            background-color: #d14d04;
        }
        .footer {
            text-align: center;
            margin-top: 30px;
            padding-top: 20px;
            border-top: 1px solid #eee;
            color: #666;
            font-size: 14px;
        }
        .footer a {
            color: #F25C05;
            text-decoration: none;
        }
        .success-icon {
            text-align: center;
            font-size: 48px;
            color: #28a745;
            margin-bottom: 20px;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <div class="success-icon">✓</div>
            <h1>Purchase Successful!</h1>
            <p>Thank you for your purchase from ArKnox Store</p>
        </div>

        <div class="content">
            <p>Dear <?= htmlspecialchars($user_name) ?>,</p>
            
            <p>Congratulations! Your purchase has been successfully completed. You now have access to download your source code.</p>

            <p><strong>📄 Invoice Attached:</strong> Please find your detailed invoice attached to this email as a PDF file for your records.</p>

            <div class="order-details">
                <h3>Order Details</h3>
                <div class="detail-row">
                    <span class="detail-label">Order Number:</span>
                    <span class="detail-value"><?= htmlspecialchars($order_number) ?></span>
                </div>
                <div class="detail-row">
                    <span class="detail-label">Product:</span>
                    <span class="detail-value"><?= htmlspecialchars($product_title) ?></span>
                </div>
                <div class="detail-row">
                    <span class="detail-label">Transaction ID:</span>
                    <span class="detail-value"><?= htmlspecialchars($transaction_id) ?></span>
                </div>
                <div class="detail-row">
                    <span class="detail-label">Base Amount:</span>
                    <span class="detail-value"><?= $currency ?> <?= isset($base_amount) ? htmlspecialchars($base_amount) : number_format($amount / 1.18, 2) ?></span>
                </div>
                <div class="detail-row">
                    <span class="detail-label">GST (18%):</span>
                    <span class="detail-value"><?= $currency ?> <?= isset($gst_amount) ? htmlspecialchars($gst_amount) : number_format($amount - ($amount / 1.18), 2) ?></span>
                </div>
                <div class="detail-row">
                    <span class="detail-label"><strong>Total Amount Paid:</strong></span>
                    <span class="detail-value"><strong><?= $currency ?> <?= htmlspecialchars($amount) ?></strong></span>
                </div>
                <div class="detail-row">
                    <span class="detail-label">Purchase Date:</span>
                    <span class="detail-value"><?= htmlspecialchars($purchase_date) ?></span>
                </div>
            </div>

            <div class="download-section">
                <h3>Download Your Product</h3>
                <p>Your source code is now available for download. Click the button below to access your purchased product:</p>
                
                <div style="text-align: center; margin: 20px 0;">
                    <a href="<?= $download_url ?>" class="btn">Download Product</a>
                    <a href="<?= $dashboard_url ?>" class="btn" style="background-color: #6c757d;">View Dashboard</a>
                </div>
                
                <p><strong>Important Notes:</strong></p>
                <ul>
                    <li>Your download access is valid for 1 year from the purchase date</li>
                    <li>You can download the product multiple times within the access period</li>
                    <li>Keep your order number safe for future reference</li>
                    <li>Your detailed invoice is attached as a PDF file to this email</li>
                    <li>If you face any issues, contact our support team</li>
                </ul>
            </div>

            <div style="background-color: #fff3cd; padding: 15px; border-radius: 5px; border-left: 4px solid #ffc107; margin: 20px 0;">
                <h4 style="color: #856404; margin-top: 0;">What's Next?</h4>
                <p style="margin-bottom: 0; color: #856404;">
                    1. Download your source code files<br>
                    2. Extract and review the documentation<br>
                    3. Follow the installation instructions<br>
                    4. Enjoy your new source code!
                </p>
            </div>
        </div>

        <div class="footer">
            <p>Thank you for choosing ArKnox Store!</p>
            <p>
                Need help? Contact us at <a href="mailto:support@arknox.com">support@arknox.com</a><br>
                Visit our website: <a href="<?= base_url() ?>">www.arknox.com</a>
            </p>
            <p style="font-size: 12px; color: #999; margin-top: 20px;">
                This is an automated email. Please do not reply to this email address.
            </p>
        </div>
    </div>
</body>
</html>
