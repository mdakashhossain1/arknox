<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Payment Reminder</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            background-color: #f8f9fc;
            margin: 0;
            padding: 0;
        }
        
        .container {
            max-width: 600px;
            margin: 0 auto;
            padding: 0;
            background: linear-gradient(135deg, #ffffff 0%, #f8f9fc 100%);
            border-radius: 15px;
            box-shadow: 0 6px 20px rgba(0,0,0,0.08);
            overflow: hidden;
        }
        
        .header {
            text-align: center;
            padding: 30px 20px;
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            border-radius: 15px 15px 0 0;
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
            color: white;
            font-weight: bold;
            font-size: 28px;
            margin: 0;
            position: relative;
            z-index: 1;
            text-shadow: 0 2px 4px rgba(0,0,0,0.1);
        }
        
        .content {
            padding: 20px 30px;
            position: relative;
        }
        
        .message {
            font-size: 16px;
            line-height: 1.6;
            color: #444;
            margin-bottom: 15px;
        }
        
        .payment-details {
            background-color: #ffffff;
            border-radius: 12px;
            padding: 15px;
            margin: 20px 0;
            box-shadow: 0 4px 10px rgba(0,0,0,0.05);
        }
        
        .payment-title {
            font-size: 18px;
            font-weight: bold;
            color: #4e73df;
            margin-bottom: 15px;
            border-bottom: 1px solid #e3e6f0;
            padding-bottom: 10px;
        }
        
        .payment-table {
            width: 100%;
            border-collapse: collapse;
            margin-bottom: 15px;
        }
        
        .payment-table th {
            background-color: #f8f9fc;
            color: #5a5c69;
            font-weight: bold;
            text-align: left;
            padding: 10px;
            border-bottom: 1px solid #e3e6f0;
        }
        
        .payment-table td {
            padding: 10px;
            border-bottom: 1px solid #e3e6f0;
            color: #5a5c69;
        }
        
        .payment-table tr:last-child td {
            border-bottom: none;
        }
        
        .payment-status {
            display: inline-block;
            padding: 5px 10px;
            border-radius: 30px;
            font-size: 12px;
            font-weight: bold;
            background-color: #ffcccb;
            color: #e74a3b;
        }
        
        .cta-button {
            display: inline-block;
            padding: 10px 25px;
            background: linear-gradient(90deg, #4e73df, #224abe);
            color: white;
            text-decoration: none;
            border-radius: 30px;
            font-weight: bold;
            margin: 20px 0;
            box-shadow: 0 4px 8px rgba(0,0,0,0.1);
            transition: transform 0.2s;
        }
        
        .cta-button:hover {
            transform: translateY(-2px);
        }
        
        .footer {
            text-align: center;
            padding: 20px 0;
            color: #888;
            font-size: 12px;
            border-top: 1px solid #eee;
            background-color: #f8f9fc;
        }
        
        .social-links {
            margin: 15px 0;
        }
        
        .social-links a {
            display: inline-block;
            margin: 0 10px;
            text-decoration: none;
        }
        
        .social-links img {
            width: 24px;
            height: 24px;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>Payment Reminder</h1>
        </div>
        
        <div class="content">
            <p class="message">
                Dear <?php echo $first_name . ' ' . $last_name; ?>,
            </p>
            
            <p class="message">
                We hope this email finds you well. This is a friendly reminder that you have pending payment(s) for your project(s) with Arknox Technology.
            </p>
            
            <div class="payment-details">
                <div class="payment-title">Pending Payment Details</div>
                
                <table class="payment-table">
                    <thead>
                        <tr>
                            <th>Project</th>
                            <th>Payment Label</th>
                            <th>Due Date</th>
                            <th>Amount</th>
                            <th>Status</th>
                        </tr>
                    </thead>
                    <tbody>
                        <?php foreach ($pending_payments as $payment): ?>
                        <tr>
                            <td><?php echo $payment['project_name']; ?></td>
                            <td><?php echo $payment['label']; ?></td>
                            <td><?php echo date('d M Y', strtotime($payment['payment_date'])); ?></td>
                            <td><?php echo $payment['currency'] . ' ' . $payment['amount']; ?></td>
                            <td><span class="payment-status">Pending</span></td>
                        </tr>
                        <?php endforeach; ?>
                    </tbody>
                </table>
            </div>
            
            <p class="message">
                Please complete your payment at your earliest convenience to ensure uninterrupted service. If you have any questions or need assistance with the payment process, please don't hesitate to contact us.
            </p>
            
            <a href="<?php echo base_url('users/pending_payment'); ?>" class="cta-button">View & Pay Now</a>
            
            <p class="message">
                Thank you for your prompt attention to this matter.
            </p>
            
            <p class="message">
                Best regards,<br>
                The Arknox Technology Team
            </p>
            
            <div class="social-links">
                <?php
                // Load social media helper and get dynamic links
                $CI =& get_instance();
                $CI->load->helper('social_media');
                echo render_email_social_media_links();
                ?>
            </div>
        </div>
        
        <div class="footer">
            <p>This is an automated message. Please do not reply to this email.</p>
            <p>&copy; <?php echo date('Y'); ?> Arknox Technology. All rights reserved.</p>
        </div>
    </div>
</body>
</html>
