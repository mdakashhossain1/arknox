<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Payment Confirmation</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            line-height: 1.6;
            color: #333;
            margin: 0;
            padding: 0;
        }
        .container {
            max-width: 600px;
            margin: 50px auto;
            padding: 20px;
            background-color: #ffffff;
            border-radius: 15px;
            box-shadow: 0 6px 20px rgba(0,0,0,0.08);
            overflow: hidden;
        }
        .header {
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            padding: 30px 20px;
            text-align: center;
            border-radius: 12px 12px 0 0;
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
        .content {
            padding: 20px;
            background-color: #f8f9fc;
        }
        .footer {
            text-align: center;
            padding: 20px;
            font-size: 12px;
            color: #666;
        }
        .payment-details {
            background: linear-gradient(135deg, #f8f9fc 0%, #e3e6f0 100%);
            border: 2px solid #F25C05;
            padding: 25px;
            margin: 30px 0;
            border-radius: 12px;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.1);
        }
        .payment-details table {
            width: 100%;
            border-collapse: collapse;
        }
        .payment-details th, .payment-details td {
            padding: 10px;
            text-align: left;
            border-bottom: 1px solid #ddd;
        }
        .payment-details th {
            width: 40%;
        }
        .button {
            display: inline-block;
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            padding: 15px 30px;
            text-decoration: none;
            border-radius: 25px;
            margin-top: 20px;
            font-weight: 600;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
            transition: all 0.3s ease;
        }

        .button:hover {
            transform: translateY(-2px);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.4);
        }

        .icon {
            font-size: 18px;
            margin-right: 8px;
            display: inline-block;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1><span class="icon">✅</span>Payment Confirmation</h1>
        </div>
        <div class="content">
            <p>Dear <?php echo $user_name; ?>,</p>
            
            <p>Thank you for your payment. We are pleased to confirm that your payment has been successfully processed.</p>

            <p><strong>📄 Invoice Attached:</strong> Please find your detailed invoice attached to this email as a PDF file for your records.</p>
            
            <div class="payment-details">
                <h3><span class="icon">💳</span>Payment Details:</h3>
                <table>
                    <tr>
                        <th>Transaction ID:</th>
                        <td><?php echo $transaction_id; ?></td>
                    </tr>
                    <tr>
                        <th>Base Amount:</th>
                        <td><?php echo $currency; ?> <?php echo isset($base_amount) ? $base_amount : number_format($amount / 1.18, 2); ?></td>
                    </tr>
                    <tr>
                        <th>GST (18%):</th>
                        <td><?php echo $currency; ?> <?php echo isset($gst_amount) ? $gst_amount : number_format($amount - ($amount / 1.18), 2); ?></td>
                    </tr>
                    <tr>
                        <th><strong>Total Amount:</strong></th>
                        <td><strong><?php echo $currency; ?> <?php echo $amount; ?></strong></td>
                    </tr>
                    <tr>
                        <th>Payment Date:</th>
                        <td><?php echo $payment_date; ?></td>
                    </tr>
                    <tr>
                        <th>Payment Method:</th>
                        <td><?php echo $payment_method; ?></td>
                    </tr>
                    <tr>
                        <th>Status:</th>
                        <td><strong style="color: green;">Success</strong></td>
                    </tr>
                </table>
            </div>
            
            <p>You can view your payment history and project details by logging into your account.</p>
            
            <a href="<?php echo $dashboard_url; ?>" class="button">View Dashboard</a>
            
            <p>If you have any questions or concerns regarding your payment, please don't hesitate to contact our support team.</p>
            
            <p>Thank you for choosing our services.</p>
            
            <p>Best regards,<br>ArKnox Team</p>
        </div>
        <div class="footer">
            <p>&copy; <?php echo date('Y'); ?> ArKnox. All rights reserved.</p>
            <p>This is an automated email, please do not reply to this message.</p>
        </div>
    </div>
</body>
</html>
