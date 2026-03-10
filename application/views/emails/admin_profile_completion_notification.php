<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>User Profile Completed - Admin Notification</title>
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
            background-color: white;
            border-radius: 10px;
            box-shadow: 0 0 20px rgba(0,0,0,0.1);
            overflow: hidden;
        }
        .header {
            background: linear-gradient(135deg, #4e73df 0%, #224abe 100%);
            color: white;
            padding: 30px;
            text-align: center;
        }
        .header h1 {
            margin: 0;
            font-size: 24px;
            font-weight: 600;
        }
        .header .subtitle {
            margin: 10px 0 0 0;
            font-size: 16px;
            opacity: 0.9;
        }
        .content {
            padding: 30px;
        }
        .alert {
            background-color: #d4edda;
            border: 1px solid #c3e6cb;
            color: #155724;
            padding: 15px;
            border-radius: 5px;
            margin-bottom: 25px;
        }
        .alert-icon {
            font-size: 18px;
            margin-right: 10px;
        }
        .user-details {
            background-color: #f8f9fa;
            border-radius: 8px;
            padding: 25px;
            margin: 20px 0;
        }
        .user-details h3 {
            color: #4e73df;
            margin-top: 0;
            margin-bottom: 20px;
            font-size: 18px;
            border-bottom: 2px solid #e3e6f0;
            padding-bottom: 10px;
        }
        .detail-grid {
            display: grid;
            grid-template-columns: 1fr 1fr;
            gap: 15px;
            margin-bottom: 20px;
        }
        .detail-item {
            background-color: white;
            padding: 15px;
            border-radius: 5px;
            border-left: 4px solid #4e73df;
        }
        .detail-label {
            font-weight: 600;
            color: #5a5c69;
            font-size: 12px;
            text-transform: uppercase;
            margin-bottom: 5px;
        }
        .detail-value {
            color: #333;
            font-size: 14px;
            word-break: break-word;
        }
        .full-width {
            grid-column: 1 / -1;
        }
        .kyc-info {
            background-color: #fff3cd;
            border: 1px solid #ffeaa7;
            color: #856404;
            padding: 15px;
            border-radius: 5px;
            margin: 15px 0;
        }
        .action-buttons {
            text-align: center;
            margin: 30px 0;
        }
        .btn {
            display: inline-block;
            padding: 12px 25px;
            margin: 0 10px;
            text-decoration: none;
            border-radius: 5px;
            font-weight: 600;
            font-size: 14px;
            transition: all 0.3s ease;
        }
        .btn-primary {
            background-color: #4e73df;
            color: white;
        }
        .btn-secondary {
            background-color: #6c757d;
            color: white;
        }
        .btn:hover {
            transform: translateY(-2px);
            box-shadow: 0 4px 8px rgba(0,0,0,0.2);
        }
        .footer {
            background-color: #f8f9fa;
            padding: 20px;
            text-align: center;
            font-size: 12px;
            color: #6c757d;
            border-top: 1px solid #e3e6f0;
        }
        .completion-badge {
            background-color: #28a745;
            color: white;
            padding: 8px 15px;
            border-radius: 20px;
            font-size: 12px;
            font-weight: 600;
            display: inline-block;
            margin-bottom: 15px;
        }
        @media (max-width: 600px) {
            .detail-grid {
                grid-template-columns: 1fr;
            }
            .btn {
                display: block;
                margin: 10px 0;
            }
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>🎉 User Profile Completed</h1>
            <div class="subtitle">New user has completed their full profile verification</div>
        </div>
        
        <div class="content">
            <div class="alert">
                <span class="alert-icon">✅</span>
                <strong>Profile Verification Complete!</strong> 
                A user has successfully completed all required profile information and is ready for verification.
            </div>

            <div class="completion-badge">
                ✓ 100% Profile Complete
            </div>

            <div class="user-details">
                <h3>👤 User Information</h3>
                
                <div class="detail-grid">
                    <div class="detail-item">
                        <div class="detail-label">User ID</div>
                        <div class="detail-value">#<?= $user_id ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Registration Date</div>
                        <div class="detail-value"><?= date('M j, Y', strtotime($created_at)) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Full Name</div>
                        <div class="detail-value"><?= htmlspecialchars($first_name . ' ' . $last_name) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Username</div>
                        <div class="detail-value">@<?= htmlspecialchars($username) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Email Address</div>
                        <div class="detail-value"><?= htmlspecialchars($email) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Phone Number</div>
                        <div class="detail-value"><?= htmlspecialchars($phone) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Gender</div>
                        <div class="detail-value"><?= htmlspecialchars($gender) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Date of Birth</div>
                        <div class="detail-value"><?= htmlspecialchars($dob) ?></div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Citizenship</div>
                        <div class="detail-value"><?= htmlspecialchars($citizenship ?? '') ?></div>
                    </div>
                    <?php if (!empty($alternate_phone)): ?>
                    <div class="detail-item">
                        <div class="detail-label">Alternate Phone</div>
                        <div class="detail-value"><?= htmlspecialchars($alternate_phone) ?></div>
                    </div>
                    <?php endif; ?>
                    <div class="detail-item full-width">
                        <div class="detail-label">Address</div>
                        <div class="detail-value"><?= htmlspecialchars($address ?? '') ?></div>
                    </div>
                </div>

                <?php if (!empty($kyc_document)): ?>
                <div class="kyc-info">
                    <strong>📄 KYC Document:</strong> User has uploaded KYC document: <code><?= htmlspecialchars($kyc_document) ?></code>
                    <br><small>Please verify the document for account approval.</small>
                </div>
                <?php endif; ?>

                <div style="margin-top: 20px; padding-top: 15px; border-top: 1px solid #e3e6f0;">
                    <div class="detail-label">Profile Completed On</div>
                    <div class="detail-value" style="color: #28a745; font-weight: 600;"><?= $completion_date ?></div>
                </div>
            </div>

            <div class="action-buttons">
                <a href="<?= $user_profile_url ?>" class="btn btn-primary">
                    👁️ View User Profile
                </a>
                <a href="<?= $admin_dashboard_url ?>" class="btn btn-secondary">
                    📊 Admin Dashboard
                </a>
            </div>

            <div style="background-color: #e7f3ff; border: 1px solid #b8daff; color: #004085; padding: 15px; border-radius: 5px; margin-top: 20px;">
                <strong>📋 Next Steps:</strong>
                <ul style="margin: 10px 0; padding-left: 20px;">
                    <li>Review user profile information for accuracy</li>
                    <li>Verify KYC document if uploaded</li>
                    <li>Approve or request additional information if needed</li>
                    <li>User can now access all platform features</li>
                </ul>
            </div>
        </div>

        <div class="footer">
            <p><strong>ArKnox Admin System</strong></p>
            <p>This is an automated notification. Profile completion timestamp: <?= $completion_date ?></p>
            <p>&copy; <?= date('Y') ?> ArKnox. All rights reserved.</p>
        </div>
    </div>
</body>
</html>
