<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="">
    <meta name="author" content="">

    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">

    <style>
        .icon-option:hover {
            background-color: #f8f9fa !important;
            border-color: #007bff !important;
            transform: scale(1.05);
        }

        .icon-option.bg-primary {
            background-color: #007bff !important;
            color: white !important;
            border-color: #007bff !important;
        }

        .icon-option.bg-primary:hover {
            background-color: #0056b3 !important;
            border-color: #0056b3 !important;
        }

        #iconPreview .badge {
            font-size: 0.9em;
            padding: 8px 12px;
        }

        #iconPreview i {
            margin-right: 5px;
        }

        .platform-suggestion {
            animation: fadeIn 0.3s ease-in;
        }

        @keyframes fadeIn {
            from { opacity: 0; transform: translateY(-10px); }
            to { opacity: 1; transform: translateY(0); }
        }

        .icon-picker-search {
            position: sticky;
            top: 0;
            background: white;
            z-index: 10;
            padding: 10px 0;
            border-bottom: 1px solid #dee2e6;
            margin-bottom: 15px;
        }
    </style>
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">General Settings</h1>
                    <p class="mb-4"></p>Configure system-wide settings for your application.</p>

                    <!-- Settings Tabs -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <ul class="nav nav-tabs card-header-tabs" id="settingsTabs" role="tablist">
                                <li class="nav-item">
                                    <a class="nav-link active" id="smtp-tab" data-toggle="tab" href="#smtp" role="tab" aria-controls="smtp" aria-selected="true">SMTP Settings</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="payment-tab" data-toggle="tab" href="#payment" role="tab" aria-controls="payment" aria-selected="false">Payment Gateway</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="google-oauth-tab" data-toggle="tab" href="#google-oauth" role="tab" aria-controls="google-oauth" aria-selected="false">Google OAuth</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="maintenance-tab" data-toggle="tab" href="#maintenance" role="tab" aria-controls="maintenance" aria-selected="false">Maintenance</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="payment-reminders-tab" data-toggle="tab" href="#payment-reminders" role="tab" aria-controls="payment-reminders" aria-selected="false">Payment Reminders</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="turnstile-tab" data-toggle="tab" href="#turnstile" role="tab" aria-controls="turnstile" aria-selected="false">Turnstile Security</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="social-media-tab" data-toggle="tab" href="#social-media" role="tab" aria-controls="social-media" aria-selected="false">Social Media</a>
                                </li>
                                <li class="nav-item">
                                    <a class="nav-link" id="messages-tab" data-toggle="tab" href="#messages" role="tab" aria-controls="messages" aria-selected="false">Messages</a>
                                </li>
                            </ul>
                        </div>
                        <div class="card-body">
                            <div class="tab-content" id="settingsTabsContent">
                                <!-- SMTP Settings Tab -->
                                <div class="tab-pane fade show active" id="smtp" role="tabpanel" aria-labelledby="smtp-tab">
                                    <h5 class="mb-3">Email Server Configuration</h5>
                                    <form id="smtpSettingsForm">
                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="protocol">Protocol</label>
                                                    <select class="form-control" id="protocol" name="protocol">
                                                        <option value="smtp" <?php echo ($smtp_settings['protocol'] == 'smtp') ? 'selected' : ''; ?>>SMTP</option>
                                                        <option value="sendmail" <?php echo ($smtp_settings['protocol'] == 'sendmail') ? 'selected' : ''; ?>>Sendmail</option>
                                                        <option value="mail" <?php echo ($smtp_settings['protocol'] == 'mail') ? 'selected' : ''; ?>>Mail</option>
                                                    </select>
                                                </div>
                                                <div class="form-group">
                                                    <label for="smtp_host">SMTP Host</label>
                                                    <input type="text" class="form-control" id="smtp_host" name="smtp_host" value="<?php echo $smtp_settings['smtp_host']; ?>" placeholder="e.g., smtp.gmail.com">
                                                </div>
                                                <div class="form-group">
                                                    <label for="smtp_port">SMTP Port</label>
                                                    <input type="text" class="form-control" id="smtp_port" name="smtp_port" value="<?php echo $smtp_settings['smtp_port']; ?>" placeholder="e.g., 465, 587">
                                                </div>
                                                <div class="form-group">
                                                    <label for="smtp_crypto">Encryption</label>
                                                    <select class="form-control" id="smtp_crypto" name="smtp_crypto">
                                                        <option value="ssl" <?php echo ($smtp_settings['smtp_crypto'] == 'ssl') ? 'selected' : ''; ?>>SSL</option>
                                                        <option value="tls" <?php echo ($smtp_settings['smtp_crypto'] == 'tls') ? 'selected' : ''; ?>>TLS</option>
                                                        <option value="" <?php echo ($smtp_settings['smtp_crypto'] == '') ? 'selected' : ''; ?>>None</option>
                                                    </select>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="smtp_user">SMTP Username</label>
                                                    <input type="text" class="form-control" id="smtp_user" name="smtp_user" value="<?php echo $smtp_settings['smtp_user']; ?>" placeholder="Email address">
                                                </div>
                                                <div class="form-group">
                                                    <label for="smtp_pass">SMTP Password</label>
                                                    <input type="password" class="form-control" id="smtp_pass" name="smtp_pass" value="<?php echo $smtp_settings['smtp_pass']; ?>" placeholder="Password">
                                                </div>
                                                <div class="form-group">
                                                    <label for="mailtype">Mail Type</label>
                                                    <select class="form-control" id="mailtype" name="mailtype">
                                                        <option value="html" <?php echo ($smtp_settings['mailtype'] == 'html') ? 'selected' : ''; ?>>HTML</option>
                                                        <option value="text" <?php echo ($smtp_settings['mailtype'] == 'text') ? 'selected' : ''; ?>>Text</option>
                                                    </select>
                                                </div>
                                                <div class="form-group">
                                                    <label for="charset">Character Set</label>
                                                    <input type="text" class="form-control" id="charset" name="charset" value="<?php echo $smtp_settings['charset']; ?>" placeholder="e.g., utf-8">
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-save"></i> Save SMTP Settings
                                        </button>
                                        <button type="button" id="testEmailBtn" class="btn btn-info ml-2">
                                            <i class="fas fa-paper-plane"></i> Test Email
                                        </button>
                                    </form>
                                </div>

                                <!-- Payment Gateway Tab -->
                                <div class="tab-pane fade" id="payment" role="tabpanel" aria-labelledby="payment-tab">
                                    <div class="alert alert-info">
                                        <i class="fas fa-info-circle"></i>
                                        <strong>Environment Detection:</strong> The system automatically uses <strong>Test Keys</strong> for localhost environments and <strong>Live Keys</strong> for production domains.
                                    </div>

                                    <!-- Razorpay Section -->
                                    <h5 class="mb-3"><i class="fab fa-cc-stripe"></i> Razorpay Payment Gateway</h5>
                                    <form id="razorpaySettingsForm">
                                        <!-- Live Keys Section -->
                                        <div class="card mb-3">
                                            <div class="card-header bg-success text-white">
                                                <h6 class="mb-0"><i class="fas fa-globe"></i> Live/Production Keys</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="live_key_id">Live Key ID</label>
                                                            <input type="text" class="form-control" id="live_key_id" name="live_key_id" value="<?php echo $razorpay_settings['live_key_id'] ?? ''; ?>" placeholder="rzp_live_xxxxxxxxxx">
                                                            <small class="form-text text-muted">Used for production/live environment</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="live_key_secret">Live Key Secret</label>
                                                            <input type="password" class="form-control" id="live_key_secret" name="live_key_secret" value="<?php echo $razorpay_settings['live_key_secret'] ?? ''; ?>" placeholder="Enter Live Key Secret">
                                                            <small class="form-text text-muted">Keep this secret secure</small>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Test Keys Section -->
                                        <div class="card mb-3">
                                            <div class="card-header bg-warning text-dark">
                                                <h6 class="mb-0"><i class="fas fa-flask"></i> Test/Development Keys</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="test_key_id">Test Key ID</label>
                                                            <input type="text" class="form-control" id="test_key_id" name="test_key_id" value="<?php echo $razorpay_settings['test_key_id'] ?? ''; ?>" placeholder="rzp_test_xxxxxxxxxx">
                                                            <small class="form-text text-muted">Used for localhost/development environment</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="test_key_secret">Test Key Secret</label>
                                                            <input type="password" class="form-control" id="test_key_secret" name="test_key_secret" value="<?php echo $razorpay_settings['test_key_secret'] ?? ''; ?>" placeholder="Enter Test Key Secret">
                                                            <small class="form-text text-muted">Safe to use for testing</small>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- General Settings -->
                                        <div class="form-group">
                                            <div class="custom-control custom-switch">
                                                <input type="checkbox" class="custom-control-input" id="is_active" name="is_active" <?php echo ($razorpay_settings['is_active']) ? 'checked' : ''; ?>>
                                                <label class="custom-control-label" for="is_active">Enable Razorpay Payment Gateway</label>
                                            </div>
                                        </div>

                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-save"></i> Save Razorpay Settings
                                        </button>
                                    </form>

                                    <hr class="my-5">

                                    <!-- Cashfree Section -->
                                    <h5 class="mb-3"><i class="fas fa-money-bill-wave"></i> Cashfree Payment Gateway</h5>
                                    <form id="cashfreeSettingsForm">
                                        <!-- Live Keys Section -->
                                        <div class="card mb-3">
                                            <div class="card-header bg-success text-white">
                                                <h6 class="mb-0"><i class="fas fa-globe"></i> Live/Production Keys</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="cf_live_app_id">Live App ID</label>
                                                            <input type="text" class="form-control" id="cf_live_app_id" name="live_app_id" value="<?php echo $cashfree_settings['live_app_id'] ?? ''; ?>" placeholder="Enter Live App ID">
                                                            <small class="form-text text-muted">Used for production/live environment</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="cf_live_secret_key">Live Secret Key</label>
                                                            <input type="password" class="form-control" id="cf_live_secret_key" name="live_secret_key" value="<?php echo $cashfree_settings['live_secret_key'] ?? ''; ?>" placeholder="Enter Live Secret Key">
                                                            <small class="form-text text-muted">Keep this secret secure</small>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Test Keys Section -->
                                        <div class="card mb-3">
                                            <div class="card-header bg-warning text-dark">
                                                <h6 class="mb-0"><i class="fas fa-flask"></i> Test/Development Keys</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="cf_test_app_id">Test App ID</label>
                                                            <input type="text" class="form-control" id="cf_test_app_id" name="test_app_id" value="<?php echo $cashfree_settings['test_app_id'] ?? ''; ?>" placeholder="Enter Test App ID">
                                                            <small class="form-text text-muted">Used for localhost/development environment</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="cf_test_secret_key">Test Secret Key</label>
                                                            <input type="password" class="form-control" id="cf_test_secret_key" name="test_secret_key" value="<?php echo $cashfree_settings['test_secret_key'] ?? ''; ?>" placeholder="Enter Test Secret Key">
                                                            <small class="form-text text-muted">Safe to use for testing</small>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Webhook Configuration -->
                                        <div class="card mb-3">
                                            <div class="card-header bg-info text-white">
                                                <h6 class="mb-0"><i class="fas fa-webhook"></i> Webhook Configuration</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="alert alert-info">
                                                    <i class="fas fa-info-circle"></i>
                                                    <strong>Webhook URL:</strong> <code><?php echo base_url('payment/cashfree_webhook'); ?></code>
                                                    <br>
                                                    <small>Add this URL to your Cashfree dashboard to receive payment notifications.</small>
                                                </div>
                                                <div class="form-group">
                                                    <label for="cf_webhook_secret">Webhook Secret Key</label>
                                                    <input type="password" class="form-control" id="cf_webhook_secret" name="webhook_secret" value="<?php echo $cashfree_settings['webhook_secret'] ?? ''; ?>" placeholder="Enter Webhook Secret Key">
                                                    <small class="form-text text-muted">Used to verify webhook authenticity (find this in your Cashfree dashboard)</small>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- General Settings -->
                                        <div class="form-group">
                                            <div class="custom-control custom-switch">
                                                <input type="checkbox" class="custom-control-input" id="cf_is_active" name="is_active" <?php echo ($cashfree_settings['is_active'] ?? false) ? 'checked' : ''; ?>>
                                                <label class="custom-control-label" for="cf_is_active">Enable Cashfree Payment Gateway</label>
                                            </div>
                                        </div>

                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-save"></i> Save Cashfree Settings
                                        </button>
                                    </form>
                                </div>

                                <!-- Google OAuth Tab -->
                                <div class="tab-pane fade" id="google-oauth" role="tabpanel" aria-labelledby="google-oauth-tab">
                                    <h5 class="mb-3">Google OAuth Settings</h5>
                                    <div class="alert alert-info">
                                        <i class="fas fa-info-circle"></i> Configure Google OAuth credentials for user login and registration.
                                    </div>
                                    <form id="googleOAuthSettingsForm">
                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="client_id">Google Client ID</label>
                                                    <input type="text" class="form-control" id="client_id" name="client_id" value="<?php echo $google_oauth_settings['client_id']; ?>" placeholder="Enter Google Client ID">
                                                    <small class="form-text text-muted">Obtain from Google Cloud Console</small>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="client_secret">Google Client Secret</label>
                                                    <input type="password" class="form-control" id="client_secret" name="client_secret" value="<?php echo $google_oauth_settings['client_secret']; ?>" placeholder="Enter Google Client Secret">
                                                    <small class="form-text text-muted">Keep this secret and secure</small>
                                                </div>
                                            </div>
                                        </div>
                                        <div class="form-group">
                                            <div class="custom-control custom-switch">
                                                <input type="checkbox" class="custom-control-input" id="google_is_active" name="is_active" <?php echo (isset($google_oauth_settings['is_active']) && $google_oauth_settings['is_active']) ? 'checked' : ''; ?>>
                                                <label class="custom-control-label" for="google_is_active">Enable Google OAuth Login</label>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-save"></i> Save Google OAuth Settings
                                        </button>
                                    </form>
                                </div>

                                <!-- Maintenance Tab -->
                                <div class="tab-pane fade" id="maintenance" role="tabpanel" aria-labelledby="maintenance-tab">
                                    <h5 class="mb-3">Site Maintenance Mode</h5>
                                    <form id="maintenanceSettingsForm">
                                        <div class="row">
                                            <div class="col-md-12">
                                                <div class="form-group">
                                                    <div class="custom-control custom-switch">
                                                        <input type="checkbox" class="custom-control-input" id="maintenance_is_active" name="is_active" <?php echo (isset($maintenance_settings['is_active']) && $maintenance_settings['is_active']) ? 'checked' : ''; ?>>
                                                        <label class="custom-control-label" for="maintenance_is_active">Enable Maintenance Mode</label>
                                                    </div>
                                                    <small class="form-text text-muted">When enabled, visitors will see a maintenance page instead of the normal website.</small>
                                                </div>
                                            </div>
                                        </div>
                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="maintenance_title">Maintenance Page Title</label>
                                                    <input type="text" class="form-control" id="maintenance_title" name="title" value="<?php echo isset($maintenance_settings['title']) ? htmlspecialchars($maintenance_settings['title']) : 'Site Under Maintenance'; ?>" placeholder="Site Under Maintenance">
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="maintenance_message">Maintenance Message</label>
                                                    <textarea class="form-control" id="maintenance_message" name="message" rows="3" placeholder="Our website is currently undergoing maintenance. Please check back later."><?php echo isset($maintenance_settings['message']) ? htmlspecialchars($maintenance_settings['message']) : 'Our website is currently undergoing maintenance. Please check back later.'; ?></textarea>
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-warning">
                                            <i class="fas fa-tools"></i> Update Maintenance Settings
                                        </button>
                                    </form>
                                </div>

                                <!-- Payment Reminders Tab -->
                                <div class="tab-pane fade" id="payment-reminders" role="tabpanel" aria-labelledby="payment-reminders-tab">
                                    <h5 class="mb-3">Payment Reminder Settings</h5>
                                    <form id="paymentReminderSettingsForm">
                                        <div class="row">
                                            <div class="col-md-12">
                                                <div class="form-group">
                                                    <div class="custom-control custom-switch">
                                                        <input type="checkbox" class="custom-control-input" id="payment_reminder_is_active" name="is_active" <?php echo (isset($payment_reminder_settings['is_active']) && $payment_reminder_settings['is_active']) ? 'checked' : ''; ?>>
                                                        <label class="custom-control-label" for="payment_reminder_is_active">Enable Payment Reminders</label>
                                                    </div>
                                                    <small class="form-text text-muted">When enabled, automatic payment reminder emails will be sent to users with pending payments.</small>
                                                </div>
                                            </div>
                                        </div>

                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="frequency_days">Reminder Frequency (Days)</label>
                                                    <input type="number" class="form-control" id="frequency_days" name="frequency_days"
                                                           value="<?php echo isset($payment_reminder_settings['frequency_days']) ? $payment_reminder_settings['frequency_days'] : 7; ?>"
                                                           min="1" max="365" placeholder="Enter number of days">
                                                    <small class="form-text text-muted">Number of days between reminder emails (minimum: 1 day, maximum: 365 days).</small>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="last_sent_display">Last Reminder Sent</label>
                                                    <input type="text" class="form-control" id="last_sent_display"
                                                           value="<?php echo isset($payment_reminder_settings['last_sent']) && $payment_reminder_settings['last_sent'] ? date('Y-m-d H:i:s', strtotime($payment_reminder_settings['last_sent'])) : 'Never'; ?>"
                                                           readonly>
                                                    <small class="form-text text-muted">Timestamp of the last payment reminder email sent.</small>
                                                </div>
                                            </div>
                                        </div>

                                        <div class="row">
                                            <div class="col-md-12">
                                                <div class="form-group">
                                                    <div class="custom-control custom-checkbox">
                                                        <input type="checkbox" class="custom-control-input" id="reset_last_sent" name="reset_last_sent">
                                                        <label class="custom-control-label" for="reset_last_sent">Reset Last Sent Date</label>
                                                    </div>
                                                    <small class="form-text text-muted">Check this to reset the last sent date, which will allow reminders to be sent immediately on the next cron run.</small>
                                                </div>
                                            </div>
                                        </div>

                                        <div class="alert alert-info">
                                            <h6><i class="fas fa-info-circle"></i> How Payment Reminders Work:</h6>
                                            <ul class="mb-0">
                                                <li><strong>Frequency:</strong> Reminders are sent based on the frequency setting above.</li>
                                                <li><strong>Automatic:</strong> The system automatically tracks when reminders were last sent.</li>
                                                <li><strong>Cron Job:</strong> Reminders are processed by the automated cron job system.</li>
                                                <li><strong>Smart Scheduling:</strong> Only sends reminders when enough time has passed since the last reminder.</li>
                                            </ul>
                                        </div>

                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-save"></i> Save Payment Reminder Settings
                                        </button>
                                    </form>
                                </div>

                                <!-- Turnstile Security Tab -->
                                <div class="tab-pane fade" id="turnstile" role="tabpanel" aria-labelledby="turnstile-tab">
                                    <h5 class="mb-3">Cloudflare Turnstile Security Settings</h5>
                                    <div class="alert alert-info">
                                        <i class="fas fa-shield-alt"></i> Configure Cloudflare Turnstile for bot protection on login forms.
                                    </div>
                                    <form id="turnstileSettingsForm">
                                        <!-- Testing Mode Toggle -->
                                        <div class="row">
                                            <div class="col-md-12">
                                                <div class="form-group">
                                                    <div class="custom-control custom-switch">
                                                        <input type="checkbox" class="custom-control-input" id="testing_mode" name="testing_mode" <?php echo (isset($turnstile_settings['testing_mode']) && $turnstile_settings['testing_mode']) ? 'checked' : ''; ?>>
                                                        <label class="custom-control-label" for="testing_mode">
                                                            <strong>Testing Mode</strong>
                                                            <span class="badge badge-warning ml-2">Development</span>
                                                        </label>
                                                    </div>
                                                    <small class="form-text text-muted">When enabled, uses test keys that always pass. Disable for production.</small>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Production Keys Section -->
                                        <div class="card mb-3">
                                            <div class="card-header">
                                                <h6 class="mb-0"><i class="fas fa-globe"></i> Production Keys (Live Environment)</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="production_site_key">Production Site Key</label>
                                                            <input type="text" class="form-control" id="production_site_key" name="production_site_key"
                                                                   value="<?php echo isset($turnstile_settings['production_site_key']) ? $turnstile_settings['production_site_key'] : ''; ?>"
                                                                   placeholder="Enter your production site key">
                                                            <small class="form-text text-muted">Visible to users - get from Cloudflare Dashboard</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="production_secret_key">Production Secret Key</label>
                                                            <input type="password" class="form-control" id="production_secret_key" name="production_secret_key"
                                                                   value="<?php echo isset($turnstile_settings['production_secret_key']) ? $turnstile_settings['production_secret_key'] : ''; ?>"
                                                                   placeholder="Enter your production secret key">
                                                            <small class="form-text text-muted">Keep this secure - server-side only</small>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Test Keys Section -->
                                        <div class="card mb-3">
                                            <div class="card-header">
                                                <h6 class="mb-0"><i class="fas fa-flask"></i> Test Keys (Development)</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="test_site_key">Test Site Key</label>
                                                            <input type="text" class="form-control" id="test_site_key" name="test_site_key"
                                                                   value="<?php echo isset($turnstile_settings['test_site_key']) ? $turnstile_settings['test_site_key'] : '1x00000000000000000000AA'; ?>"
                                                                   readonly>
                                                            <small class="form-text text-muted">Cloudflare test key - always passes</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-6">
                                                        <div class="form-group">
                                                            <label for="test_secret_key">Test Secret Key</label>
                                                            <input type="text" class="form-control" id="test_secret_key" name="test_secret_key"
                                                                   value="<?php echo isset($turnstile_settings['test_secret_key']) ? $turnstile_settings['test_secret_key'] : '1x0000000000000000000000000000000AA'; ?>"
                                                                   readonly>
                                                            <small class="form-text text-muted">Cloudflare test secret - always passes</small>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Widget Configuration -->
                                        <div class="card mb-3">
                                            <div class="card-header">
                                                <h6 class="mb-0"><i class="fas fa-cog"></i> Widget Configuration</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="row">
                                                    <div class="col-md-4">
                                                        <div class="form-group">
                                                            <label for="theme">Theme</label>
                                                            <select class="form-control" id="theme" name="theme">
                                                                <option value="light" <?php echo (isset($turnstile_settings['theme']) && $turnstile_settings['theme'] == 'light') ? 'selected' : ''; ?>>Light</option>
                                                                <option value="dark" <?php echo (isset($turnstile_settings['theme']) && $turnstile_settings['theme'] == 'dark') ? 'selected' : ''; ?>>Dark</option>
                                                                <option value="auto" <?php echo (isset($turnstile_settings['theme']) && $turnstile_settings['theme'] == 'auto') ? 'selected' : ''; ?>>Auto</option>
                                                            </select>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-4">
                                                        <div class="form-group">
                                                            <label for="size">Size</label>
                                                            <select class="form-control" id="size" name="size">
                                                                <option value="normal" <?php echo (isset($turnstile_settings['size']) && $turnstile_settings['size'] == 'normal') ? 'selected' : ''; ?>>Normal (300x65px)</option>
                                                                <option value="compact" <?php echo (isset($turnstile_settings['size']) && $turnstile_settings['size'] == 'compact') ? 'selected' : ''; ?>>Compact (150x140px)</option>
                                                                <option value="flexible" <?php echo (isset($turnstile_settings['size']) && $turnstile_settings['size'] == 'flexible') ? 'selected' : ''; ?>>Flexible (100% width)</option>
                                                            </select>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-4">
                                                        <div class="form-group">
                                                            <label for="timeout">API Timeout (seconds)</label>
                                                            <input type="number" class="form-control" id="timeout" name="timeout"
                                                                   value="<?php echo isset($turnstile_settings['timeout']) ? $turnstile_settings['timeout'] : 30; ?>"
                                                                   min="5" max="120" placeholder="30">
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Security Settings -->
                                        <div class="row">
                                            <div class="col-md-12">
                                                <div class="form-group">
                                                    <div class="custom-control custom-switch">
                                                        <input type="checkbox" class="custom-control-input" id="required" name="required" <?php echo (isset($turnstile_settings['required']) && $turnstile_settings['required']) ? 'checked' : ''; ?>>
                                                        <label class="custom-control-label" for="required">Require Turnstile Verification</label>
                                                    </div>
                                                    <small class="form-text text-muted">When enabled, users must complete Turnstile verification to login.</small>
                                                </div>
                                            </div>
                                        </div>

                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-shield-alt"></i> Save Turnstile Settings
                                        </button>
                                    </form>
                                </div>

                                <!-- Social Media Settings Tab -->
                                <div class="tab-pane fade" id="social-media" role="tabpanel" aria-labelledby="social-media-tab">
                                    <h5 class="mb-3">Social Media Links Management</h5>
                                    <div class="alert alert-info">
                                        <i class="fas fa-info-circle"></i> Add and manage your social media links that will appear in the website footer. You can add only the platforms you need.
                                    </div>

                                    <!-- Add New Social Media Link Form -->
                                    <div class="card mb-4">
                                        <div class="card-header">
                                            <h6 class="mb-0"><i class="fas fa-plus"></i> Add New Social Media Link</h6>
                                        </div>
                                        <div class="card-body">
                                            <form id="addSocialMediaForm">
                                                <div class="row">
                                                    <div class="col-md-3">
                                                        <div class="form-group">
                                                            <label for="platform">Platform Name</label>
                                                            <input type="text" class="form-control" id="platform" name="platform"
                                                                   placeholder="e.g., Facebook, WhatsApp, Instagram" required>
                                                            <div id="platformSuggestions" class="mt-1" style="display: none;">
                                                                <small class="text-muted">Suggested icons will appear as you type</small>
                                                            </div>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-4">
                                                        <div class="form-group">
                                                            <label for="url">URL or Phone Number</label>
                                                            <input type="text" class="form-control" id="url" name="url"
                                                                   placeholder="https://facebook.com/yourpage or +1234567890" required>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-3">
                                                        <div class="form-group">
                                                            <label for="icon">Icon Class (FontAwesome)</label>
                                                            <div class="input-group">
                                                                <input type="text" class="form-control" id="icon" name="icon"
                                                                       placeholder="fab fa-facebook" readonly>
                                                                <div class="input-group-append">
                                                                    <button type="button" class="btn btn-outline-secondary" id="iconPickerBtn">
                                                                        <i class="fas fa-icons"></i>
                                                                    </button>
                                                                </div>
                                                            </div>
                                                            <div id="iconPreview" class="mt-2" style="display: none;">
                                                                <span class="badge badge-light">
                                                                    <i id="previewIcon" class="fas fa-link"></i>
                                                                    <span id="previewText">fas fa-link</span>
                                                                </span>
                                                            </div>
                                                            <small class="form-text text-muted">Click the icon button to select</small>
                                                        </div>
                                                    </div>
                                                    <div class="col-md-2">
                                                        <div class="form-group">
                                                            <label>&nbsp;</label>
                                                            <div class="custom-control custom-switch">
                                                                <input type="checkbox" class="custom-control-input" id="is_active" name="is_active" checked>
                                                                <label class="custom-control-label" for="is_active">Active</label>
                                                            </div>
                                                        </div>
                                                    </div>
                                                </div>
                                                <button type="submit" class="btn btn-primary">
                                                    <i class="fas fa-plus"></i> Add Social Media Link
                                                </button>
                                            </form>
                                        </div>
                                    </div>

                                    <!-- Existing Social Media Links -->
                                    <div class="card">
                                        <div class="card-header">
                                            <h6 class="mb-0"><i class="fas fa-list"></i> Existing Social Media Links</h6>
                                        </div>
                                        <div class="card-body">
                                            <div id="socialMediaLinksContainer">
                                                <div class="text-center py-4">
                                                    <i class="fas fa-spinner fa-spin fa-2x text-muted"></i>
                                                    <p class="text-muted mt-2">Loading social media links...</p>
                                                </div>
                                            </div>
                                        </div>
                                    </div>

                                </div>

                                <!-- Messages Tab -->
                                <div class="tab-pane fade" id="messages" role="tabpanel" aria-labelledby="messages-tab">
                                    <h5 class="mb-3">Support Messages</h5>
                                    <div class="table-responsive">
                                        <table id="messagesTable" class="table table-bordered" width="100%" cellspacing="0">
                                            <thead>
                                                <tr>
                                                    <th>ID</th>
                                                    <th>Name</th>
                                                    <th>Username</th>
                                                    <th>Message</th>
                                                    <th>Category</th>
                                                    <th>Status</th>
                                                    <th>Time</th>
                                                    <th>Action</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

    <!-- JavaScript imports -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <!-- Include Moment.js -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/moment.js/2.29.4/moment.min.js"></script>


    <script>
        $(document).ready(function () {
            // Initialize the DataTable
            moment.updateLocale('en', {
                relativeTime: {
                    future: 'in %s',
                    past: '%s',
                    s: 'a few seconds',
                    ss: '%d sec ago',
                    m: '1 min ago',
                    mm: '%d min ago',
                    h: '1 hour ago',
                    hh: '%d hours ago',
                    d: '1 day ago',
                    dd: '%d days ago',
                    M: '1 month ago',
                    MM: '%d months ago',
                    y: '1 year ago',
                    yy: '%d years ago'
                }
            });

            // Initialize Messages DataTable
            const messagesTable = $('#messagesTable').DataTable({
                ajax: {
                    url: '<?php echo base_url("Admin/get_messages"); ?>',
                    dataSrc: ''
                },
                columns: [
                    { data: 'id' },
                    { data: 'name' },
                    { data: 'username' },
                    { data: 'message' },
                    { data: 'category' },
                    {
                        data: 'status',
                        render: function (data, type, row) {
                            const statusClass = data === 'read' ? 'text-success' : 'text-danger';
                            const buttonText = data === 'read' ? 'Mark as Unread' : 'Mark as Read';
                            return `
                        <span class="${statusClass}" id="status-${row.id}">${data}</span>
                        <button class="btn btn-sm btn-secondary toggle-status-btn" data-id="${row.id}" data-status="${data}">
                            ${buttonText}
                        </button>
                    `;
                        }
                    },
                    {
                        data: 'created_at',
                        render: function (data, type, row) {
                            if (data) {
                                return moment(data).fromNow();
                            } else {
                                return 'N/A';
                            }
                        }
                    },
                    {
                        data: 'id',
                        render: function (data) {
                            return `
                        <button class="btn btn-danger btn-sm delete-btn" data-id="${data}">
                            <i class="fas fa-trash-alt"></i> Delete
                        </button>`;
                        }
                    }
                ]
            });

            // Handle SMTP Settings Form Submission
            $('#smtpSettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_smtp_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#smtpSettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#smtpSettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#smtpSettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Handle Razorpay Settings Form Submission
            $('#razorpaySettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_razorpay_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#razorpaySettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#razorpaySettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#razorpaySettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Handle Cashfree Settings Form Submission
            $('#cashfreeSettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_cashfree_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#cashfreeSettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#cashfreeSettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#cashfreeSettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Handle Google OAuth Settings Form Submission
            $('#googleOAuthSettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_google_oauth_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#googleOAuthSettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#googleOAuthSettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#googleOAuthSettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Handle Maintenance Settings Form Submission
            $('#maintenanceSettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_maintenance_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#maintenanceSettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#maintenanceSettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#maintenanceSettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Handle Turnstile Settings Form Submission
            $('#turnstileSettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_turnstile_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#turnstileSettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#turnstileSettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#turnstileSettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Test Email Button
            $('#testEmailBtn').on('click', function() {
                Swal.fire({
                    title: 'Send Test Email',
                    input: 'email',
                    inputLabel: 'Email address to send test to:',
                    inputPlaceholder: 'Enter email address',
                    showCancelButton: true,
                    confirmButtonText: 'Send Test Email',
                    showLoaderOnConfirm: true,
                    preConfirm: (email) => {
                        return $.ajax({
                            url: '<?php echo base_url("Admin/send_test_email"); ?>',
                            type: 'POST',
                            data: { email: email },
                            dataType: 'json'
                        }).then(response => {
                            if (response.status !== 'success') {
                                throw new Error(response.message || 'Failed to send test email');
                            }
                            return response;
                        }).catch(error => {
                            Swal.showValidationMessage(`Request failed: ${error.message || 'Unknown error'}`);
                        });
                    },
                    allowOutsideClick: () => !Swal.isLoading()
                }).then((result) => {
                    if (result.isConfirmed) {
                        Swal.fire({
                            title: 'Success!',
                            text: result.value.message || 'Test email sent successfully',
                            icon: 'success'
                        });
                    }
                });
            });

            // Handle Payment Reminder Settings Form Submission
            $('#paymentReminderSettingsForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/update_payment_reminder_settings"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('#paymentReminderSettingsForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#paymentReminderSettingsForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            }).then((result) => {
                                // Reload page to refresh the "last sent" timestamp
                                location.reload();
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#paymentReminderSettingsForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Load social media links on page load
            loadSocialMediaLinks();

            // Handle Add Social Media Form Submission
            $('#addSocialMediaForm').on('submit', function(e) {
                e.preventDefault();

                $.ajax({
                    url: '<?php echo base_url("Admin/add_social_media_link"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    dataType: 'json',
                    beforeSend: function() {
                        $('#addSocialMediaForm button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('#addSocialMediaForm button[type="submit"]').prop('disabled', false);

                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Success!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            });
                            // Clear form and reload links
                            $('#addSocialMediaForm')[0].reset();
                            $('#is_active').prop('checked', true);
                            loadSocialMediaLinks();
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        $('#addSocialMediaForm button[type="submit"]').prop('disabled', false);
                        Swal.fire({
                            title: 'Error!',
                            text: 'An unexpected error occurred.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Function to load social media links
            function loadSocialMediaLinks() {
                $.ajax({
                    url: '<?php echo base_url("Admin/get_social_media_links"); ?>',
                    type: 'GET',
                    dataType: 'json',
                    success: function(links) {
                        renderSocialMediaLinks(links);
                    },
                    error: function() {
                        $('#socialMediaLinksContainer').html(
                            '<div class="alert alert-danger"><i class="fas fa-exclamation-triangle"></i> Error loading social media links.</div>'
                        );
                    }
                });
            }

            // Function to render social media links
            function renderSocialMediaLinks(links) {
                let html = '';

                if (links.length === 0) {
                    html = '<div class="text-center py-4"><i class="fas fa-info-circle fa-2x text-muted"></i><p class="text-muted mt-2">No social media links added yet. Add your first link above!</p></div>';
                } else {
                    html = '<div class="table-responsive"><table class="table table-hover"><thead><tr><th>Platform</th><th>URL/Phone</th><th>Icon</th><th>Status</th><th>Actions</th></tr></thead><tbody>';

                    links.forEach(function(link) {
                        const statusBadge = link.is_active ? '<span class="badge badge-success">Active</span>' : '<span class="badge badge-secondary">Inactive</span>';
                        const iconPreview = link.icon ? `<i class="${link.icon}"></i>` : '<i class="fas fa-link"></i>';

                        html += `
                            <tr>
                                <td><strong>${link.platform}</strong></td>
                                <td><small>${link.url}</small></td>
                                <td>${iconPreview} <small class="text-muted">${link.icon || 'fas fa-link'}</small></td>
                                <td>${statusBadge}</td>
                                <td>
                                    <button class="btn btn-sm btn-primary edit-link" data-id="${link.id}" title="Edit">
                                        <i class="fas fa-edit"></i>
                                    </button>
                                    <button class="btn btn-sm btn-danger delete-link" data-id="${link.id}" title="Delete">
                                        <i class="fas fa-trash"></i>
                                    </button>
                                </td>
                            </tr>
                        `;
                    });

                    html += '</tbody></table></div>';
                }

                $('#socialMediaLinksContainer').html(html);
            }

            // Handle edit link
            $(document).on('click', '.edit-link', function() {
                const linkId = $(this).data('id');

                // Get current link data
                $.ajax({
                    url: '<?php echo base_url("Admin/get_social_media_links"); ?>',
                    type: 'GET',
                    dataType: 'json',
                    success: function(links) {
                        const link = links.find(l => l.id === linkId);
                        if (link) {
                            showEditModal(link);
                        }
                    }
                });
            });

            // Handle delete link
            $(document).on('click', '.delete-link', function() {
                const linkId = $(this).data('id');

                Swal.fire({
                    title: 'Are you sure?',
                    text: "This social media link will be permanently deleted!",
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonColor: '#d33',
                    cancelButtonColor: '#3085d6',
                    confirmButtonText: 'Yes, delete it!'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?php echo base_url("Admin/delete_social_media_link"); ?>',
                            type: 'POST',
                            data: { link_id: linkId },
                            dataType: 'json',
                            success: function(response) {
                                if (response.status === 'success') {
                                    Swal.fire('Deleted!', response.message, 'success');
                                    loadSocialMediaLinks();
                                } else {
                                    Swal.fire('Error!', response.message, 'error');
                                }
                            },
                            error: function() {
                                Swal.fire('Error!', 'An unexpected error occurred.', 'error');
                            }
                        });
                    }
                });
            });

            // Function to show edit modal
            function showEditModal(link) {
                Swal.fire({
                    title: 'Edit Social Media Link',
                    html: `
                        <div class="form-group text-left">
                            <label for="edit_platform">Platform Name</label>
                            <input type="text" id="edit_platform" class="form-control" value="${link.platform}" required>
                        </div>
                        <div class="form-group text-left">
                            <label for="edit_url">URL or Phone Number</label>
                            <input type="text" id="edit_url" class="form-control" value="${link.url}" required>
                        </div>
                        <div class="form-group text-left">
                            <label for="edit_icon">Icon Class</label>
                            <div class="input-group">
                                <input type="text" id="edit_icon" class="form-control" value="${link.icon || ''}" placeholder="fab fa-facebook" readonly>
                                <div class="input-group-append">
                                    <button type="button" class="btn btn-outline-secondary" id="editIconPickerBtn">
                                        <i class="fas fa-icons"></i>
                                    </button>
                                </div>
                            </div>
                            <div id="editIconPreview" class="mt-2" ${link.icon ? '' : 'style="display: none;"'}>
                                <span class="badge badge-light">
                                    <i class="${link.icon || 'fas fa-link'}"></i>
                                    <span>${link.icon || 'fas fa-link'}</span>
                                </span>
                            </div>
                        </div>
                        <div class="form-group text-left">
                            <div class="custom-control custom-switch">
                                <input type="checkbox" class="custom-control-input" id="edit_is_active" ${link.is_active ? 'checked' : ''}>
                                <label class="custom-control-label" for="edit_is_active">Active</label>
                            </div>
                        </div>
                    `,
                    showCancelButton: true,
                    confirmButtonText: 'Update Link',
                    didOpen: () => {
                        // Handle edit icon picker button
                        $('#editIconPickerBtn').on('click', function() {
                            loadIconPicker();
                            $('#iconPickerModal').modal('show');

                            // Override the select button for edit mode
                            $('#selectIconBtn').off('click').on('click', function() {
                                if (selectedIcon) {
                                    $('#edit_icon').val(selectedIcon);
                                    updateEditIconPreview(selectedIcon);
                                    $('#iconPickerModal').modal('hide');
                                    selectedIcon = '';
                                    $('#selectIconBtn').prop('disabled', true);
                                }
                            });
                        });

                        // Handle platform-based suggestions for edit
                        $('#edit_platform').on('input', function() {
                            const platformName = $(this).val().toLowerCase().trim();

                            if (platformName && platformIconMap[platformName]) {
                                const suggestedIcon = platformIconMap[platformName];
                                $('#edit_icon').val(suggestedIcon);
                                updateEditIconPreview(suggestedIcon);
                            }
                        });

                        function updateEditIconPreview(iconClass) {
                            if (iconClass) {
                                $('#editIconPreview i').attr('class', iconClass);
                                $('#editIconPreview span').text(iconClass);
                                $('#editIconPreview').show();
                            } else {
                                $('#editIconPreview').hide();
                            }
                        }
                    },
                    preConfirm: () => {
                        const platform = document.getElementById('edit_platform').value;
                        const url = document.getElementById('edit_url').value;
                        const icon = document.getElementById('edit_icon').value;
                        const is_active = document.getElementById('edit_is_active').checked;

                        if (!platform || !url) {
                            Swal.showValidationMessage('Platform name and URL are required');
                            return false;
                        }

                        return { platform, url, icon, is_active };
                    }
                }).then((result) => {
                    if (result.isConfirmed) {
                        const data = result.value;
                        data.link_id = link.id;

                        $.ajax({
                            url: '<?php echo base_url("Admin/update_social_media_link"); ?>',
                            type: 'POST',
                            data: data,
                            dataType: 'json',
                            success: function(response) {
                                if (response.status === 'success') {
                                    Swal.fire('Updated!', response.message, 'success');
                                    loadSocialMediaLinks();
                                } else {
                                    Swal.fire('Error!', response.message, 'error');
                                }
                            },
                            error: function() {
                                Swal.fire('Error!', 'An unexpected error occurred.', 'error');
                            }
                        });
                    }
                });
            }

            // Handle toggle status button click
            $('#messagesTable').on('click', '.toggle-status-btn', function () {
                const messageId = $(this).data('id');
                const currentStatus = $(this).data('status');
                const newStatus = currentStatus === 'read' ? 'unread' : 'read';

                // If setting to "read," prompt for a reply
                if (newStatus === 'read') {
                    Swal.fire({
                        title: 'Reply to Message',
                        input: 'textarea',
                        inputLabel: 'Your reply:',
                        inputPlaceholder: 'Type your reply here...',
                        showCancelButton: true,
                        confirmButtonText: 'Save Reply & Mark as Read',
                        preConfirm: (reply) => {
                            return new Promise((resolve) => {
                                $.ajax({
                                    url: '<?php echo base_url("Admin/toggle_message_status"); ?>/' + messageId,
                                    type: 'POST',
                                    data: { status: newStatus, reply: reply },
                                    success: function (response) {
                                        const result = JSON.parse(response);
                                        if (result.status === 'success') {
                                            Swal.fire('Updated!', 'The message status and reply have been saved.', 'success');
                                            messagesTable.ajax.reload(); // Reload the DataTable
                                        } else {
                                            Swal.fire('Error!', 'Failed to update the message.', 'error');
                                        }
                                    },
                                    error: function () {
                                        Swal.fire('Error!', 'Server error. Try again later.', 'error');
                                    }
                                });
                            });
                        }
                    });
                } else {
                    // For toggling to unread, no reply is needed
                    $.ajax({
                        url: '<?php echo base_url("Admin/toggle_message_status"); ?>/' + messageId,
                        type: 'POST',
                        data: { status: newStatus },
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Updated!', 'The message status has been updated.', 'success');
                                messagesTable.ajax.reload(); // Reload the DataTable
                            } else {
                                Swal.fire('Error!', 'Failed to update the message status.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error!', 'Server error. Try again later.', 'error');
                        }
                    });
                }
            });


            // Handle delete button click
            $('#messagesTable').on('click', '.delete-btn', function () {
                const messageId = $(this).data('id');

                Swal.fire({
                    title: 'Are you sure?',
                    text: "This action cannot be undone!",
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonColor: '#3085d6',
                    cancelButtonColor: '#d33',
                    confirmButtonText: 'Yes, delete it!'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?php echo base_url("Admin/delete_message"); ?>/' + messageId,
                            type: 'DELETE',
                            success: function (response) {
                                const result = JSON.parse(response);
                                if (result.status === 'success') {
                                    Swal.fire('Deleted!', 'The message has been deleted.', 'success');
                                    messagesTable.ajax.reload(); // Reload the DataTable
                                } else {
                                    Swal.fire('Error!', 'Failed to delete the message.', 'error');
                                }
                            },
                            error: function () {
                                Swal.fire('Error!', 'Server error. Try again later.', 'error');
                            }
                        });
                    }
                });
            });

            // Platform-based icon suggestions
            const platformIconMap = {
                'facebook': 'fab fa-facebook',
                'twitter': 'fab fa-twitter',
                'x': 'fab fa-x-twitter',
                'instagram': 'fab fa-instagram',
                'linkedin': 'fab fa-linkedin',
                'youtube': 'fab fa-youtube',
                'whatsapp': 'fab fa-whatsapp',
                'telegram': 'fab fa-telegram',
                'github': 'fab fa-github',
                'pinterest': 'fab fa-pinterest',
                'tiktok': 'fab fa-tiktok',
                'snapchat': 'fab fa-snapchat',
                'discord': 'fab fa-discord',
                'reddit': 'fab fa-reddit',
                'tumblr': 'fab fa-tumblr',
                'skype': 'fab fa-skype',
                'viber': 'fab fa-viber',
                'wechat': 'fab fa-weixin',
                'line': 'fab fa-line',
                'email': 'fas fa-envelope',
                'phone': 'fas fa-phone',
                'website': 'fas fa-globe',
                'blog': 'fas fa-blog'
            };

            // Popular social media icons for the picker
            const popularIcons = [
                { class: 'fab fa-facebook', name: 'Facebook' },
                { class: 'fab fa-twitter', name: 'Twitter' },
                { class: 'fab fa-x-twitter', name: 'X (Twitter)' },
                { class: 'fab fa-instagram', name: 'Instagram' },
                { class: 'fab fa-linkedin', name: 'LinkedIn' },
                { class: 'fab fa-youtube', name: 'YouTube' },
                { class: 'fab fa-whatsapp', name: 'WhatsApp' },
                { class: 'fab fa-telegram', name: 'Telegram' },
                { class: 'fab fa-github', name: 'GitHub' },
                { class: 'fab fa-pinterest', name: 'Pinterest' },
                { class: 'fab fa-tiktok', name: 'TikTok' },
                { class: 'fab fa-snapchat', name: 'Snapchat' },
                { class: 'fab fa-discord', name: 'Discord' },
                { class: 'fab fa-reddit', name: 'Reddit' },
                { class: 'fab fa-tumblr', name: 'Tumblr' },
                { class: 'fab fa-skype', name: 'Skype' },
                { class: 'fab fa-viber', name: 'Viber' },
                { class: 'fab fa-weixin', name: 'WeChat' },
                { class: 'fab fa-line', name: 'Line' },
                { class: 'fas fa-envelope', name: 'Email' },
                { class: 'fas fa-phone', name: 'Phone' },
                { class: 'fas fa-globe', name: 'Website' },
                { class: 'fas fa-blog', name: 'Blog' },
                { class: 'fas fa-link', name: 'Generic Link' }
            ];

            let selectedIcon = '';

            // Handle platform name input for auto-suggestions
            $('#platform').on('input', function() {
                const platformName = $(this).val().toLowerCase().trim();

                if (platformName && platformIconMap[platformName]) {
                    const suggestedIcon = platformIconMap[platformName];
                    $('#icon').val(suggestedIcon);
                    updateIconPreview(suggestedIcon);

                    $('#platformSuggestions').html(`
                        <small class="text-success">
                            <i class="fas fa-magic"></i> Auto-suggested:
                            <span class="badge badge-success">
                                <i class="${suggestedIcon}"></i> ${suggestedIcon}
                            </span>
                        </small>
                    `).show();
                } else {
                    $('#platformSuggestions').hide();
                }
            });

            // Handle icon picker button click
            $('#iconPickerBtn').on('click', function() {
                loadIconPicker();
                $('#iconPickerModal').modal('show');
            });

            // Function to load icon picker
            function loadIconPicker() {
                // Load popular icons
                let popularHtml = '';
                popularIcons.forEach(function(icon) {
                    popularHtml += `
                        <div class="col-2 mb-3">
                            <div class="icon-option text-center p-2 border rounded"
                                 data-icon="${icon.class}"
                                 style="cursor: pointer; transition: all 0.2s;">
                                <i class="${icon.class} fa-2x mb-1"></i>
                                <small class="d-block">${icon.name}</small>
                            </div>
                        </div>
                    `;
                });
                $('#popularIcons').html(popularHtml);

                // Load additional FontAwesome icons
                const additionalIcons = [
                    'fas fa-heart', 'fas fa-star', 'fas fa-home', 'fas fa-user',
                    'fas fa-cog', 'fas fa-search', 'fas fa-plus', 'fas fa-minus',
                    'fas fa-edit', 'fas fa-trash', 'fas fa-download', 'fas fa-upload',
                    'fas fa-play', 'fas fa-pause', 'fas fa-stop', 'fas fa-music',
                    'fas fa-video', 'fas fa-camera', 'fas fa-image', 'fas fa-file',
                    'fas fa-folder', 'fas fa-calendar', 'fas fa-clock', 'fas fa-map',
                    'fas fa-shopping-cart', 'fas fa-credit-card', 'fas fa-money-bill',
                    'fas fa-gift', 'fas fa-trophy', 'fas fa-medal', 'fas fa-award'
                ];

                let allIconsHtml = '';
                additionalIcons.forEach(function(iconClass) {
                    const iconName = iconClass.replace('fas fa-', '').replace('fab fa-', '').replace('-', ' ');
                    allIconsHtml += `
                        <div class="col-2 mb-2">
                            <div class="icon-option text-center p-2 border rounded"
                                 data-icon="${iconClass}"
                                 style="cursor: pointer; transition: all 0.2s;">
                                <i class="${iconClass} fa-lg mb-1"></i>
                                <small class="d-block text-capitalize">${iconName}</small>
                            </div>
                        </div>
                    `;
                });
                $('#allIcons').html(allIconsHtml);

                // Handle icon selection
                $('.icon-option').on('click', function() {
                    $('.icon-option').removeClass('bg-primary text-white');
                    $(this).addClass('bg-primary text-white');
                    selectedIcon = $(this).data('icon');
                    $('#selectIconBtn').prop('disabled', false);
                });
            }

            // Handle icon selection
            $('#selectIconBtn').on('click', function() {
                if (selectedIcon) {
                    $('#icon').val(selectedIcon);
                    updateIconPreview(selectedIcon);
                    $('#iconPickerModal').modal('hide');
                    selectedIcon = '';
                    $('#selectIconBtn').prop('disabled', true);
                }
            });

            // Function to update icon preview
            function updateIconPreview(iconClass) {
                if (iconClass) {
                    $('#previewIcon').attr('class', iconClass);
                    $('#previewText').text(iconClass);
                    $('#iconPreview').show();
                } else {
                    $('#iconPreview').hide();
                }
            }

            // Handle icon search
            $('#iconSearch').on('input', function() {
                const searchTerm = $(this).val().toLowerCase();
                $('.icon-option').each(function() {
                    const iconName = $(this).find('small').text().toLowerCase();
                    const iconClass = $(this).data('icon').toLowerCase();

                    if (iconName.includes(searchTerm) || iconClass.includes(searchTerm)) {
                        $(this).parent().show();
                    } else {
                        $(this).parent().hide();
                    }
                });
            });

            // Reset modal when closed
            $('#iconPickerModal').on('hidden.bs.modal', function() {
                $('.icon-option').removeClass('bg-primary text-white');
                selectedIcon = '';
                $('#selectIconBtn').prop('disabled', true);
                $('#iconSearch').val('');
                $('.icon-option').parent().show();
            });
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

    <!-- Icon Picker Modal -->
    <div class="modal fade" id="iconPickerModal" tabindex="-1" role="dialog" aria-labelledby="iconPickerModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg" role="document">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title" id="iconPickerModalLabel">
                        <i class="fas fa-icons"></i> Select Social Media Icon
                    </h5>
                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
                <div class="modal-body">
                    <!-- Search Box -->
                    <div class="form-group">
                        <label for="iconSearch">Search Icons</label>
                        <input type="text" class="form-control" id="iconSearch" placeholder="Search for icons...">
                    </div>

                    <!-- Popular Social Media Icons -->
                    <div class="mb-4">
                        <h6 class="text-primary"><i class="fab fa-font-awesome"></i> Popular Social Media Icons</h6>
                        <div class="row" id="popularIcons">
                            <!-- Popular icons will be loaded here -->
                        </div>
                    </div>

                    <!-- All FontAwesome Icons -->
                    <div class="mb-4">
                        <h6 class="text-secondary"><i class="fas fa-th"></i> All FontAwesome Icons</h6>
                        <div class="row" id="allIcons" style="max-height: 300px; overflow-y: auto;">
                            <!-- All icons will be loaded here -->
                        </div>
                    </div>
                </div>
                <div class="modal-footer">
                    <button type="button" class="btn btn-secondary" data-dismiss="modal">Cancel</button>
                    <button type="button" class="btn btn-primary" id="selectIconBtn" disabled>Select Icon</button>
                </div>
            </div>
        </div>
    </div>

</body>

</html>