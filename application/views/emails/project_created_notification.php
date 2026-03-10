<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>New Project Created - <?php echo $project_name; ?></title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: 'Nunito', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
            line-height: 1.6;
            color: #5a5c69;
            background-color: #f8f9fc;
            margin: 0;
            padding: 0;
        }
        
        .email-container {
            max-width: 600px;
            margin: 0 auto;
            background-color: #ffffff;
            box-shadow: 0 0.15rem 1.75rem 0 rgba(58, 59, 69, 0.15);
        }
        
        .header {
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            padding: 30px 20px;
            text-align: center;
            position: relative;
            overflow: hidden;
        }
        
        .header::before {
            content: '';
            position: absolute;
            top: -50%;
            left: -50%;
            width: 200%;
            height: 200%;
            background: url('data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><pattern id="grain" width="100" height="100" patternUnits="userSpaceOnUse"><circle cx="25" cy="25" r="1" fill="rgba(255,255,255,0.1)"/><circle cx="75" cy="75" r="1" fill="rgba(255,255,255,0.1)"/><circle cx="50" cy="10" r="0.5" fill="rgba(255,255,255,0.05)"/></pattern></defs><rect width="100" height="100" fill="url(%23grain)"/></svg>');
            opacity: 0.1;
            animation: float 20s ease-in-out infinite;
        }
        
        @keyframes float {
            0%, 100% { transform: translateY(0px) rotate(0deg); }
            50% { transform: translateY(-10px) rotate(1deg); }
        }
        
        .logo {
            width: 60px;
            height: 60px;
            background-color: rgba(255, 255, 255, 0.2);
            border-radius: 50%;
            margin: 0 auto 15px;
            display: flex;
            align-items: center;
            justify-content: center;
            position: relative;
            z-index: 1;
        }
        
        .logo-icon {
            font-size: 30px;
            color: white;
            font-weight: bold;
        }
        
        .header h1 {
            font-size: 28px;
            font-weight: 400;
            margin-bottom: 5px;
            position: relative;
            z-index: 1;
        }
        
        .header p {
            font-size: 16px;
            opacity: 0.9;
            position: relative;
            z-index: 1;
        }
        
        .content {
            padding: 40px 30px;
        }
        
        .greeting {
            font-size: 18px;
            color: #3a3b45;
            margin-bottom: 20px;
        }
        
        .intro-text {
            font-size: 16px;
            color: #6e707e;
            margin-bottom: 30px;
            line-height: 1.7;
        }
        
        .project-card {
            background: linear-gradient(135deg, #f8f9fc 0%, #eaecf4 100%);
            border-radius: 12px;
            padding: 25px;
            margin: 25px 0;
            border-left: 4px solid #F25C05;
            position: relative;
            overflow: hidden;
        }
        
        .project-card::before {
            content: '';
            position: absolute;
            top: 0;
            right: 0;
            width: 100px;
            height: 100px;
            background: url('data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke="rgba(242,92,5,0.1)" stroke-width="1"><path stroke-linecap="round" stroke-linejoin="round" d="M19 21V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16m14 0h2m-2 0h-5m-9 0H3m2 0h5M9 7h1m-1 4h1m4-4h1m-1 4h1m-5 10v-5a1 1 0 011-1h2a1 1 0 011 1v5m-4 0h4"/></svg>') no-repeat center;
            opacity: 0.1;
        }
        
        .project-title {
            font-size: 22px;
            font-weight: 600;
            color: #3a3b45;
            margin-bottom: 15px;
            position: relative;
            z-index: 1;
        }
        
        .project-details {
            position: relative;
            z-index: 1;
        }
        
        .detail-row {
            display: flex;
            margin-bottom: 12px;
            align-items: flex-start;
        }
        
        .detail-label {
            font-weight: 600;
            color: #5a5c69;
            min-width: 120px;
            display: flex;
            align-items: center;
        }
        
        .detail-icon {
            font-size: 16px;
            margin-right: 8px;
            color: #F25C05;
            display: inline-block;
            width: 20px;
            text-align: center;
        }
        
        .detail-value {
            color: #6e707e;
            flex: 1;
        }
        
        .status-badge {
            display: inline-block;
            padding: 4px 12px;
            border-radius: 20px;
            font-size: 12px;
            font-weight: 600;
            text-transform: uppercase;
            letter-spacing: 0.5px;
        }
        
        .status-active {
            background-color: #d1ecf1;
            color: #0c5460;
        }
        
        .status-pending {
            background-color: #fff3cd;
            color: #856404;
        }
        
        .status-hold {
            background-color: #f8d7da;
            color: #721c24;
        }
        
        .payment-schedule {
            background: white;
            border-radius: 12px;
            padding: 25px;
            margin: 25px 0;
            border: 1px solid #e3e6f0;
            box-shadow: 0 0.125rem 0.25rem 0 rgba(58, 59, 69, 0.1);
        }
        
        .section-title {
            font-size: 20px;
            font-weight: 600;
            color: #3a3b45;
            margin-bottom: 20px;
            display: flex;
            align-items: center;
        }
        
        .section-icon {
            font-size: 24px;
            margin-right: 10px;
            color: #F25C05;
            display: inline-block;
            width: 30px;
            text-align: center;
        }
        
        .payment-item {
            display: flex;
            justify-content: space-between;
            align-items: center;
            padding: 15px 0;
            border-bottom: 1px solid #e3e6f0;
        }
        
        .payment-item:last-child {
            border-bottom: none;
        }
        
        .payment-info {
            flex: 1;
        }
        
        .payment-label {
            font-weight: 600;
            color: #5a5c69;
            margin-bottom: 4px;
        }
        
        .payment-date {
            font-size: 14px;
            color: #858796;
        }
        
        .payment-amount {
            font-size: 18px;
            font-weight: 600;
            color: #1cc88a;
        }
        
        .timeline-section {
            background: white;
            border-radius: 12px;
            padding: 25px;
            margin: 25px 0;
            border: 1px solid #e3e6f0;
            box-shadow: 0 0.125rem 0.25rem 0 rgba(58, 59, 69, 0.1);
        }
        
        .timeline-item {
            display: flex;
            align-items: center;
            margin-bottom: 15px;
        }
        
        .timeline-item:last-child {
            margin-bottom: 0;
        }
        
        .timeline-icon {
            width: 40px;
            height: 40px;
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            margin-right: 15px;
            flex-shrink: 0;
        }
        
        .timeline-icon-symbol {
            font-size: 20px;
            color: white;
            font-weight: bold;
        }
        
        .timeline-content {
            flex: 1;
        }
        
        .timeline-title {
            font-weight: 600;
            color: #3a3b45;
            margin-bottom: 4px;
        }
        
        .timeline-date {
            font-size: 14px;
            color: #858796;
        }
        
        .cta-section {
            text-align: center;
            margin: 30px 0;
        }
        
        .cta-button {
            display: inline-block;
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            color: white;
            text-decoration: none;
            padding: 15px 30px;
            border-radius: 25px;
            font-weight: 600;
            font-size: 16px;
            transition: all 0.3s ease;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
        }
        
        .cta-button:hover {
            transform: translateY(-2px);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.4);
            color: white;
            text-decoration: none;
        }
        
        .contact-info {
            background: #f8f9fc;
            border-radius: 12px;
            padding: 20px;
            margin: 25px 0;
            text-align: center;
        }
        
        .contact-title {
            font-size: 18px;
            font-weight: 600;
            color: #3a3b45;
            margin-bottom: 15px;
        }
        
        .contact-details {
            display: flex;
            justify-content: center;
            gap: 30px;
            flex-wrap: wrap;
        }
        
        .contact-item {
            display: flex;
            align-items: center;
            color: #6e707e;
            text-decoration: none;
        }
        
        .contact-icon {
            font-size: 18px;
            margin-right: 8px;
            color: #F25C05;
            display: inline-block;
            width: 22px;
            text-align: center;
        }
        
        .contact-item:hover {
            color: #F25C05;
            text-decoration: none;
        }
        
        .footer {
            background-color: #3a3b45;
            color: #b7b9cc;
            padding: 30px 20px;
            text-align: center;
        }
        
        .footer p {
            margin-bottom: 10px;
            font-size: 14px;
        }
        
        .social-links {
            margin: 20px 0;
        }
        
        .social-links a {
            display: inline-block;
            margin: 0 10px;
            color: #b7b9cc;
            text-decoration: none;
            transition: color 0.3s ease;
        }
        
        .social-links a:hover {
            color: #F25C05;
        }
        
        .social-links .social-icon {
            font-size: 24px;
            color: currentColor;
            display: inline-block;
            width: 30px;
            text-align: center;
        }
        
        @media (max-width: 600px) {
            .content {
                padding: 30px 20px;
            }
            
            .detail-row {
                flex-direction: column;
            }
            
            .detail-label {
                min-width: auto;
                margin-bottom: 5px;
            }
            
            .payment-item {
                flex-direction: column;
                align-items: flex-start;
                gap: 10px;
            }
            
            .contact-details {
                flex-direction: column;
                gap: 15px;
            }
        }
    </style>
</head>
<body>
    <div class="email-container">
        <div class="header">
            <div class="logo">
                <!-- Project Icon -->
                <span class="logo-icon">🏢</span>
            </div>
            <h1>New Project Created!</h1>
            <p>Your project has been successfully set up and is ready to begin</p>
        </div>

        <div class="content">
            <div class="greeting">
                Hello <?php echo !empty($user_first_name) ? $user_first_name : 'Valued Customer'; ?><?php echo !empty($user_last_name) ? ' ' . $user_last_name : ''; ?>!
            </div>

            <div class="intro-text">
                We're excited to inform you that your new project has been created and configured in our system. Below you'll find all the important details about your project, including the payment schedule and timeline.
            </div>

            <!-- Project Details Card -->
            <div class="project-card">
                <div class="project-title"><?php echo $project_name; ?></div>
                <div class="project-details">
                    <div class="detail-row">
                        <div class="detail-label">
                            <span class="detail-icon">📄</span>
                            Description:
                        </div>
                        <div class="detail-value"><?php echo !empty($project_purpose) ? $project_purpose : 'No description provided'; ?></div>
                    </div>
                    
                    <div class="detail-row">
                        <div class="detail-label">
                            <span class="detail-icon">✅</span>
                            Status:
                        </div>
                        <div class="detail-value">
                            <span class="status-badge status-<?php echo strtolower($project_status); ?>">
                                <?php echo ucfirst($project_status); ?>
                            </span>
                        </div>
                    </div>
                    
                    <div class="detail-row">
                        <div class="detail-label">
                            <span class="detail-icon">💰</span>
                            Total Value:
                        </div>
                        <div class="detail-value">₹<?php echo number_format(!empty($project_price) ? $project_price : 0, 2); ?></div>
                    </div>
                    
                    <div class="detail-row">
                        <div class="detail-label">
                            <span class="detail-icon">💳</span>
                            Payment Method:
                        </div>
                        <div class="detail-value"><?php echo ucfirst(!empty($mode_of_payment) ? $mode_of_payment : 'Not specified'); ?></div>
                    </div>
                </div>
            </div>

            <!-- Payment Schedule Section -->
            <?php if (!empty($payment_periods)): ?>
            <div class="payment-schedule">
                <div class="section-title">
                    <span class="section-icon">📅</span>
                    Payment Schedule
                </div>

                <?php foreach ($payment_periods as $period): ?>
                <div class="payment-item">
                    <div class="payment-info">
                        <div class="payment-label"><?php echo $period['label']; ?></div>
                        <div class="payment-date">
                            Due: <?php echo date('F j, Y', strtotime($period['payment_date'])); ?>
                            <?php if ($period['payment_status'] === 'hold' && !empty($period['hold_note'])): ?>
                                <br><small style="color: #e74a3b;">Note: <?php echo $period['hold_note']; ?></small>
                            <?php endif; ?>
                        </div>
                    </div>
                    <div class="payment-amount">₹<?php echo number_format($period['amount'], 2); ?></div>
                </div>
                <?php endforeach; ?>

                <div style="margin-top: 20px; padding-top: 20px; border-top: 2px solid #e3e6f0; text-align: center;">
                    <div style="font-size: 18px; font-weight: 600; color: #3a3b45;">
                        Total Project Value: <span style="color: #1cc88a;">₹<?php echo number_format(!empty($project_price) ? $project_price : 0, 2); ?></span>
                    </div>
                </div>
            </div>
            <?php endif; ?>

            <!-- Timeline Section -->
            <div class="timeline-section">
                <div class="section-title">
                    <span class="section-icon">⏰</span>
                    Project Timeline
                </div>

                <div class="timeline-item">
                    <div class="timeline-icon">
                        <span class="timeline-icon-symbol">🚀</span>
                    </div>
                    <div class="timeline-content">
                        <div class="timeline-title">Project Start Date</div>
                        <div class="timeline-date"><?php echo !empty($project_start_date) ? date('F j, Y', strtotime($project_start_date)) : 'To be determined'; ?></div>
                    </div>
                </div>

                <div class="timeline-item">
                    <div class="timeline-icon">
                        <span class="timeline-icon-symbol">🎯</span>
                    </div>
                    <div class="timeline-content">
                        <div class="timeline-title">Expected Completion</div>
                        <div class="timeline-date"><?php echo !empty($project_end_date) ? date('F j, Y', strtotime($project_end_date)) : 'To be determined'; ?></div>
                    </div>
                </div>
            </div>

            <!-- Call to Action -->
            <div class="cta-section">
                <p style="margin-bottom: 20px; color: #6e707e;">Ready to get started? Access your project dashboard to track progress and make payments.</p>
                <a href="<?php echo base_url('dashboard'); ?>" class="cta-button">
                    View Project Dashboard
                </a>
            </div>

            <!-- Contact Information -->
            <div class="contact-info">
                <div class="contact-title">Need Help? We're Here for You!</div>
                <div class="contact-details">
                    <a href="mailto:support@arknox.in" class="contact-item">
                        <span class="contact-icon">📧</span>
                        support@arknox.in
                    </a>
                    <a href="tel:+918787388949" class="contact-item">
                        <span class="contact-icon">📞</span>
                        +91-8787388949
                    </a>
                </div>
            </div>

            <div style="margin-top: 30px; padding-top: 20px; border-top: 1px solid #e3e6f0; color: #858796; font-size: 14px;">
                <p><strong>What's Next?</strong></p>
                <ul style="margin: 10px 0; padding-left: 20px;">
                    <li>Log in to your dashboard to view detailed project information</li>
                    <li>Review the payment schedule and set up automatic reminders</li>
                    <li>Our team will contact you within 24 hours to discuss project details</li>
                    <li>Track your project progress in real-time through your dashboard</li>
                </ul>
            </div>

            <div style="margin-top: 20px; color: #6e707e;">
                Best regards,<br>
                <strong>The ArKnox Technology Team</strong>
            </div>
        </div>

        <div class="footer">
            <div class="social-links">
                <?php
                // Load social media helper and get dynamic links
                $CI =& get_instance();
                $CI->load->helper('social_media');
                echo render_email_social_media_links();
                ?>
            </div>

            <p>This is an automated notification. Please do not reply to this email.</p>
            <p>&copy; <?php echo date('Y'); ?> ArKnox Technology. All rights reserved.</p>
            <p style="font-size: 12px; margin-top: 15px;">
                You received this email because a new project was created for your account.<br>
                If you have any questions, please contact our support team.
            </p>
        </div>
    </div>
</body>
</html>
