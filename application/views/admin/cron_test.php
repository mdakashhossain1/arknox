<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop') ?>
    <!-- Custom fonts and styles for the admin dashboard -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <!-- SweetAlert2 CSS -->
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <style>
        .log-output {
            max-height: 300px;
            overflow-y: auto;
            background-color: #f8f9fc;
            border-radius: 5px;
            padding: 15px;
            font-family: monospace;
            white-space: pre-wrap;
            font-size: 12px;
        }

        .test-card {
            height: 100%;
        }

        .test-card .card-body {
            display: flex;
            flex-direction: column;
        }

        .test-card .card-footer {
            margin-top: auto;
        }

        .status-badge {
            font-size: 0.8rem;
            padding: 0.25rem 0.5rem;
        }
    </style>
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <!-- Begin Page Content -->
                <div class="container-fluid">

                    <!-- Page Heading -->
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">Cron Job Testing Area</h1>
                        <a href="<?php echo base_url('admin/dashboard'); ?>" class="d-none d-sm-inline-block btn btn-sm btn-secondary shadow-sm">
                            <i class="fas fa-arrow-left fa-sm text-white-50"></i> Back to Dashboard
                        </a>
                    </div>

                    <!-- Cron Job Setup Guide -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                            <h6 class="m-0 font-weight-bold text-primary">Cron Job Setup Guide</h6>
                            <div class="dropdown no-arrow">
                                <a class="dropdown-toggle" href="#" role="button" id="setupDropdown" data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                    <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                </a>
                                <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in" aria-labelledby="setupDropdown">
                                    <div class="dropdown-header">Actions:</div>
                                    <a class="dropdown-item" href="#" id="copyCronCommand">Copy Cron Command</a>
                                </div>
                            </div>
                        </div>
                        <div class="card-body">
                            <h6 class="font-weight-bold">Basic Cron Command</h6>
                            <div class="bg-light p-2 rounded mb-3">
                                <code id="cronCommand">curl -s "<?php echo base_url('cron/master_cron'); ?>?token=8c6c7cf9698390d2f9e9b0189ff3434d" > /dev/null</code>
                            </div>

                            <h6 class="font-weight-bold mt-3">Cron Time Format</h6>
                            <p>Cron jobs use the following format for scheduling:</p>
                            <div class="bg-light p-2 rounded mb-2">
                                <code>* * * * *</code>
                            </div>
                            <div class="table-responsive mb-3">
                                <table class="table table-bordered table-sm">
                                    <thead class="thead-light">
                                        <tr>
                                            <th>Field</th>
                                            <th>Allowed Values</th>
                                            <th>Description</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td>Minute</td>
                                            <td>0-59</td>
                                            <td>The minute of the hour</td>
                                        </tr>
                                        <tr>
                                            <td>Hour</td>
                                            <td>0-23</td>
                                            <td>The hour of the day (24-hour format)</td>
                                        </tr>
                                        <tr>
                                            <td>Day of Month</td>
                                            <td>1-31</td>
                                            <td>The day of the month</td>
                                        </tr>
                                        <tr>
                                            <td>Month</td>
                                            <td>1-12</td>
                                            <td>The month of the year</td>
                                        </tr>
                                        <tr>
                                            <td>Day of Week</td>
                                            <td>0-6</td>
                                            <td>The day of the week (0 = Sunday)</td>
                                        </tr>
                                    </tbody>
                                </table>
                            </div>

                            <h6 class="font-weight-bold mt-3">Common Cron Schedule Examples</h6>
                            <div class="table-responsive">
                                <table class="table table-bordered table-sm">
                                    <thead class="thead-light">
                                        <tr>
                                            <th>Schedule</th>
                                            <th>Cron Expression</th>
                                            <th>Description</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td>Every minute</td>
                                            <td><code>* * * * *</code></td>
                                            <td>Run every minute of every day</td>
                                        </tr>
                                        <tr>
                                            <td>Every 5 minutes</td>
                                            <td><code>*/5 * * * *</code></td>
                                            <td>Run every 5 minutes</td>
                                        </tr>
                                        <tr>
                                            <td>Hourly</td>
                                            <td><code>0 * * * *</code></td>
                                            <td>Run at the beginning of every hour</td>
                                        </tr>
                                        <tr>
                                            <td>Daily at midnight</td>
                                            <td><code>0 0 * * *</code></td>
                                            <td>Run at 12:00 AM every day</td>
                                        </tr>
                                        <tr>
                                            <td>Daily at 3:30 AM</td>
                                            <td><code>30 3 * * *</code></td>
                                            <td>Run at 3:30 AM every day</td>
                                        </tr>
                                        <tr>
                                            <td>Weekly (Sunday)</td>
                                            <td><code>0 0 * * 0</code></td>
                                            <td>Run at midnight on Sunday</td>
                                        </tr>
                                        <tr>
                                            <td>Monthly (1st day)</td>
                                            <td><code>0 0 1 * *</code></td>
                                            <td>Run at midnight on the first day of each month</td>
                                        </tr>
                                    </tbody>
                                </table>
                            </div>

                            <h6 class="font-weight-bold mt-3">Recommended Schedule for This Application</h6>
                            <div class="bg-light p-2 rounded mb-2">
                                <code>0 0 * * *</code> <span class="text-muted">(Daily at midnight)</span>
                            </div>
                            <p class="mb-0">Full command for cPanel or other hosting control panels:</p>
                            <div class="bg-light p-2 rounded mb-3">
                                <code id="fullCronCommand">0 0 * * * curl -s "<?php echo base_url('cron/master_cron'); ?>?token=8c6c7cf9698390d2f9e9b0189ff3434d" > /dev/null</code>
                            </div>
                            <small class="text-muted">Note: Some shared hosting providers don't support seconds in cron jobs. The standard cron format only includes minutes as the smallest unit.</small>
                        </div>
                    </div>

                    <!-- Email Testing Section -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Email Testing</h6>
                        </div>
                        <div class="card-body">
                            <p class="mb-4">Test email functionality by sending sample emails to specific email addresses.</p>

                            <!-- Display Flash Messages -->
                            <?php if ($this->session->flashdata('success')): ?>
                                <div class="alert alert-success alert-dismissible fade show" role="alert">
                                    <i class="fas fa-check-circle"></i> <?php echo $this->session->flashdata('success'); ?>
                                    <button type="button" class="close" data-dismiss="alert" aria-label="Close">
                                        <span aria-hidden="true">&times;</span>
                                    </button>
                                </div>
                            <?php endif; ?>

                            <?php if ($this->session->flashdata('error')): ?>
                                <div class="alert alert-danger alert-dismissible fade show" role="alert">
                                    <i class="fas fa-exclamation-triangle"></i> <?php echo $this->session->flashdata('error'); ?>
                                    <button type="button" class="close" data-dismiss="alert" aria-label="Close">
                                        <span aria-hidden="true">&times;</span>
                                    </button>
                                </div>
                            <?php endif; ?>

                            <div class="row">
                                <!-- Payment Reminder Email Test -->
                                <div class="col-md-6 mb-4">
                                    <div class="card test-card border-left-warning">
                                        <div class="card-header bg-warning text-white">
                                            <h6 class="m-0 font-weight-bold">
                                                <i class="fas fa-money-bill-wave"></i> Payment Reminder Email
                                            </h6>
                                        </div>
                                        <div class="card-body">
                                            <p class="card-text">Send a test payment reminder email with sample payment data.</p>

                                            <?php echo form_open('crontest/send_test_payment_reminder', ['class' => 'email-test-form']); ?>
                                                <div class="form-group">
                                                    <label for="payment_email">Email Address:</label>
                                                    <input type="email" class="form-control" id="payment_email" name="email"
                                                           placeholder="Enter email address" required>
                                                </div>
                                                <div class="form-group">
                                                    <label for="user_id">User ID (Optional):</label>
                                                    <input type="number" class="form-control" id="user_id" name="user_id"
                                                           placeholder="Leave empty for sample data">
                                                    <small class="form-text text-muted">
                                                        If provided, will use real user data. Otherwise, sample data will be used.
                                                    </small>
                                                </div>
                                                <button type="submit" class="btn btn-warning btn-block">
                                                    <i class="fas fa-paper-plane"></i> Send Payment Reminder
                                                </button>
                                            <?php echo form_close(); ?>
                                        </div>
                                    </div>
                                </div>

                                <!-- Birthday Email Test -->
                                <div class="col-md-6 mb-4">
                                    <div class="card test-card border-left-success">
                                        <div class="card-header bg-success text-white">
                                            <h6 class="m-0 font-weight-bold">
                                                <i class="fas fa-birthday-cake"></i> Birthday Email
                                            </h6>
                                        </div>
                                        <div class="card-body">
                                            <p class="card-text">Send a test birthday email with celebration graphics and message.</p>

                                            <?php echo form_open('crontest/send_test_birthday_email', ['class' => 'email-test-form']); ?>
                                                <div class="form-group">
                                                    <label for="birthday_email">Email Address:</label>
                                                    <input type="email" class="form-control" id="birthday_email" name="email"
                                                           placeholder="Enter email address" required>
                                                </div>
                                                <div class="form-group">
                                                    <small class="form-text text-muted">
                                                        <i class="fas fa-info-circle"></i>
                                                        This will send a birthday email with sample user data (30 years old).
                                                    </small>
                                                </div>
                                                <button type="submit" class="btn btn-success btn-block">
                                                    <i class="fas fa-paper-plane"></i> Send Birthday Email
                                                </button>
                                            <?php echo form_close(); ?>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div class="row">
                                <div class="col-12">
                                    <div class="alert alert-info">
                                        <h6 class="alert-heading"><i class="fas fa-info-circle"></i> Email Testing Notes:</h6>
                                        <ul class="mb-0">
                                            <li>These are test emails and will not affect any real user data or notifications.</li>
                                            <li>Payment reminder emails will use sample payment data unless a valid User ID is provided.</li>
                                            <li>Birthday emails will always use sample user data (Test User, 30 years old).</li>
                                            <li>Make sure your email configuration is properly set up in the system settings.</li>
                                            <li>Check the email logs if emails are not being delivered.</li>
                                        </ul>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- SMS Testing Section -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">SMS Testing - Fast2SMS DLT Templates</h6>
                        </div>
                        <div class="card-body">
                            <p class="mb-4">Test SMS functionality using Fast2SMS DLT approved templates. All templates are pre-approved and ready for testing.</p>

                            <!-- Birthday Wish SMS -->
                            <div class="card mb-4 border-left-success">
                                <div class="card-header bg-success text-white">
                                    <h6 class="m-0 font-weight-bold">
                                        <i class="fas fa-birthday-cake"></i> Birthday Wish SMS (Template ID: 197635)
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <p class="card-text">Send birthday wishes with personalized message.</p>
                                    <form class="sms-template-form" data-action="test_birthday_wish">
                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label>Phone Number:</label>
                                                    <input type="text" class="form-control" name="phone" placeholder="9876543210" required>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label>Username:</label>
                                                    <input type="text" class="form-control" name="username" placeholder="John" required>
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-success">
                                            <i class="fas fa-paper-plane"></i> Send Birthday Wish SMS
                                        </button>
                                    </form>
                                </div>
                            </div>

                            <!-- Thank You Shopping SMS -->
                            <div class="card mb-4 border-left-info">
                                <div class="card-header bg-info text-white">
                                    <h6 class="m-0 font-weight-bold">
                                        <i class="fas fa-shopping-cart"></i> Thank You Shopping SMS (Template ID: 197636)
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <p class="card-text">Send thank you message for successful purchase.</p>
                                    <form class="sms-template-form" data-action="test_thank_you_shopping">
                                        <div class="row">
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Phone Number:</label>
                                                    <input type="text" class="form-control" name="phone" placeholder="9876543210" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Username:</label>
                                                    <input type="text" class="form-control" name="username" placeholder="John" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Amount:</label>
                                                    <input type="text" class="form-control" name="amount" placeholder="₹1,250" required>
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-info">
                                            <i class="fas fa-paper-plane"></i> Send Thank You SMS
                                        </button>
                                    </form>
                                </div>
                            </div>

                            <!-- Payment Failed SMS -->
                            <div class="card mb-4 border-left-danger">
                                <div class="card-header bg-danger text-white">
                                    <h6 class="m-0 font-weight-bold">
                                        <i class="fas fa-exclamation-triangle"></i> Payment Failed SMS (Template ID: 197637)
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <p class="card-text">Send payment failure notification.</p>
                                    <form class="sms-template-form" data-action="test_payment_failed">
                                        <div class="row">
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Phone Number:</label>
                                                    <input type="text" class="form-control" name="phone" placeholder="9876543210" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Username:</label>
                                                    <input type="text" class="form-control" name="username" placeholder="John" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Amount:</label>
                                                    <input type="text" class="form-control" name="amount" placeholder="₹1,250" required>
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-danger">
                                            <i class="fas fa-paper-plane"></i> Send Payment Failed SMS
                                        </button>
                                    </form>
                                </div>
                            </div>

                            <!-- Project Payment Received SMS -->
                            <div class="card mb-4 border-left-success">
                                <div class="card-header bg-success text-white">
                                    <h6 class="m-0 font-weight-bold">
                                        <i class="fas fa-check-circle"></i> Project Payment Received SMS (Template ID: 197638)
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <p class="card-text">Send project payment confirmation.</p>
                                    <form class="sms-template-form" data-action="test_project_payment_received">
                                        <div class="row">
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Phone Number:</label>
                                                    <input type="text" class="form-control" name="phone" placeholder="9876543210" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Username:</label>
                                                    <input type="text" class="form-control" name="username" placeholder="John" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Amount:</label>
                                                    <input type="text" class="form-control" name="amount" placeholder="₹1,250" required>
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-success">
                                            <i class="fas fa-paper-plane"></i> Send Project Payment SMS
                                        </button>
                                    </form>
                                </div>
                            </div>

                            <!-- Pending Payment SMS -->
                            <div class="card mb-4 border-left-warning">
                                <div class="card-header bg-warning text-white">
                                    <h6 class="m-0 font-weight-bold">
                                        <i class="fas fa-clock"></i> Pending Payment SMS (Template ID: 197639)
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <p class="card-text">Send pending payment reminder notification.</p>
                                    <form class="sms-template-form" data-action="test_pending_payment">
                                        <div class="row">
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Phone Number:</label>
                                                    <input type="text" class="form-control" name="phone" placeholder="9876543210" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Username:</label>
                                                    <input type="text" class="form-control" name="username" placeholder="John" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Amount:</label>
                                                    <input type="text" class="form-control" name="amount" placeholder="₹1,250" required>
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-warning">
                                            <i class="fas fa-paper-plane"></i> Send Pending Payment SMS
                                        </button>
                                    </form>
                                </div>
                            </div>

                            <!-- OTP Template SMS -->
                            <div class="card mb-4 border-left-primary">
                                <div class="card-header bg-primary text-white">
                                    <h6 class="m-0 font-weight-bold">
                                        <i class="fas fa-key"></i> OTP Template SMS (Template ID: 197640)
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <p class="card-text">Send OTP verification message.</p>
                                    <form class="sms-template-form" data-action="test_otp_template">
                                        <div class="row">
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Phone Number:</label>
                                                    <input type="text" class="form-control" name="phone" placeholder="9876543210" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>Username:</label>
                                                    <input type="text" class="form-control" name="username" placeholder="John" required>
                                                </div>
                                            </div>
                                            <div class="col-md-4">
                                                <div class="form-group">
                                                    <label>OTP (optional - auto-generated):</label>
                                                    <input type="text" class="form-control" name="otp" placeholder="123456">
                                                </div>
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-paper-plane"></i> Send OTP SMS
                                        </button>
                                    </form>
                                </div>
                            </div>

                            <div class="row">
                                <div class="col-12">
                                    <div class="alert alert-info">
                                        <h6 class="alert-heading"><i class="fas fa-info-circle"></i> SMS Testing Notes:</h6>
                                        <ul class="mb-0">
                                            <li><strong>Real SMS:</strong> This will send actual SMS messages using Fast2SMS API with DLT approved templates.</li>
                                            <li><strong>API Credentials:</strong> Make sure your Fast2SMS API key is correctly configured.</li>
                                            <li><strong>Phone Format:</strong> Use 10-digit Indian mobile number (e.g., 9876543210).</li>
                                            <li><strong>DLT Templates:</strong> All templates are pre-approved and comply with TRAI DLT regulations.</li>
                                            <li><strong>Variables:</strong> Template variables will be replaced with the values you provide.</li>
                                            <li><strong>Cost:</strong> Each SMS may incur charges based on your Fast2SMS plan.</li>
                                        </ul>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Recent Logs -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                            <h6 class="m-0 font-weight-bold text-primary">Cron Logs Management</h6>
                            <div class="dropdown no-arrow">
                                <a class="dropdown-toggle" href="#" role="button" id="logsDropdown" data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                    <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                </a>
                                <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in" aria-labelledby="logsDropdown">
                                    <div class="dropdown-header">Selection:</div>
                                    <a class="dropdown-item" href="#" id="selectAllLogs">
                                        <i class="fas fa-check-square fa-sm fa-fw mr-2 text-gray-400"></i>
                                        Select All
                                    </a>
                                    <a class="dropdown-item" href="#" id="deselectAllLogs">
                                        <i class="fas fa-square fa-sm fa-fw mr-2 text-gray-400"></i>
                                        Deselect All
                                    </a>
                                    <div class="dropdown-divider"></div>
                                    <div class="dropdown-header">Delete Actions:</div>
                                    <a class="dropdown-item" href="#" id="deleteSelectedLogs">
                                        <i class="fas fa-trash fa-sm fa-fw mr-2 text-gray-400"></i>
                                        Delete Selected
                                    </a>
                                    <a class="dropdown-item text-danger" href="#" id="deleteAllLogs">
                                        <i class="fas fa-trash-alt fa-sm fa-fw mr-2 text-danger"></i>
                                        Delete All Logs
                                    </a>
                                </div>
                            </div>
                        </div>
                        <div class="card-body">
                            <!-- Date Range Filter -->
                            <div class="row mb-3">
                                <div class="col-md-12">
                                    <div class="card border-left-info">
                                        <div class="card-body py-3">
                                            <div class="row align-items-center">
                                                <div class="col-md-3">
                                                    <label for="date_from" class="form-label mb-1">
                                                        <i class="fas fa-calendar-alt"></i> From Date:
                                                    </label>
                                                    <input type="date" class="form-control form-control-sm" id="date_from" name="date_from">
                                                </div>
                                                <div class="col-md-3">
                                                    <label for="date_to" class="form-label mb-1">
                                                        <i class="fas fa-calendar-alt"></i> To Date:
                                                    </label>
                                                    <input type="date" class="form-control form-control-sm" id="date_to" name="date_to">
                                                </div>
                                                <div class="col-md-3">
                                                    <label class="form-label mb-1">&nbsp;</label>
                                                    <div>
                                                        <button type="button" class="btn btn-info btn-sm" id="filterLogs">
                                                            <i class="fas fa-search"></i> Filter
                                                        </button>
                                                        <button type="button" class="btn btn-secondary btn-sm ml-1" id="resetFilter">
                                                            <i class="fas fa-undo"></i> Reset
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="col-md-3">
                                                    <label class="form-label mb-1">
                                                        <i class="fas fa-info-circle"></i> Quick Filters:
                                                    </label>
                                                    <div>
                                                        <button type="button" class="btn btn-outline-primary btn-sm quick-filter" data-days="1">Today</button>
                                                        <button type="button" class="btn btn-outline-primary btn-sm quick-filter ml-1" data-days="7">7 Days</button>
                                                        <button type="button" class="btn btn-outline-primary btn-sm quick-filter ml-1" data-days="30">30 Days</button>
                                                    </div>
                                                    <div class="mt-2">
                                                        <button type="button" class="btn btn-outline-danger btn-sm" id="deleteAllLogsBtn">
                                                            <i class="fas fa-trash-alt"></i> Delete All Logs
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Bulk Actions Bar -->
                            <div class="row mb-3" id="bulkActionsBar" style="display: none;">
                                <div class="col-md-12">
                                    <div class="alert alert-info mb-0">
                                        <div class="d-flex align-items-center justify-content-between">
                                            <div>
                                                <i class="fas fa-info-circle"></i>
                                                <span id="selectedCount">0</span> log(s) selected
                                            </div>
                                            <div>
                                                <button type="button" class="btn btn-danger btn-sm" id="bulkDeleteLogs">
                                                    <i class="fas fa-trash"></i> Delete Selected
                                                </button>
                                                <button type="button" class="btn btn-secondary btn-sm ml-1" id="cancelSelection">
                                                    <i class="fas fa-times"></i> Cancel
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div class="table-responsive">
                                <table class="table table-bordered" width="100%" cellspacing="0" id="logsTable">
                                    <thead>
                                        <tr>
                                            <th width="40">
                                                <div class="custom-control custom-checkbox">
                                                    <input type="checkbox" class="custom-control-input" id="selectAllCheckbox">
                                                    <label class="custom-control-label" for="selectAllCheckbox"></label>
                                                </div>
                                            </th>
                                            <th>ID</th>
                                            <th>Date/Time</th>
                                            <th>Preview</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody id="logsTableBody">
                                        <?php if (empty($recent_logs)): ?>
                                        <tr>
                                            <td colspan="5" class="text-center">No logs found</td>
                                        </tr>
                                        <?php else: ?>
                                            <?php foreach ($recent_logs as $log): ?>
                                            <tr data-log-id="<?php echo $log['id']; ?>">
                                                <td>
                                                    <div class="custom-control custom-checkbox">
                                                        <input type="checkbox" class="custom-control-input log-checkbox" id="log_<?php echo $log['id']; ?>" value="<?php echo $log['id']; ?>">
                                                        <label class="custom-control-label" for="log_<?php echo $log['id']; ?>"></label>
                                                    </div>
                                                </td>
                                                <td><?php echo $log['id']; ?></td>
                                                <td><?php echo date('M d, Y H:i:s', strtotime($log['created_at'])); ?></td>
                                                <td>
                                                    <?php
                                                    $preview = substr($log['log_content'], 0, 100);
                                                    echo htmlspecialchars($preview) . (strlen($log['log_content']) > 100 ? '...' : '');
                                                    ?>
                                                </td>
                                                <td>
                                                    <a href="<?php echo base_url('crontest/view_log/' . $log['id']); ?>" class="btn btn-info btn-sm mr-1" title="View Log">
                                                        <i class="fas fa-eye"></i>
                                                    </a>
                                                    <button class="btn btn-danger btn-sm delete-log" data-id="<?php echo $log['id']; ?>" title="Delete Log">
                                                        <i class="fas fa-trash"></i>
                                                    </button>
                                                </td>
                                            </tr>
                                            <?php endforeach; ?>
                                        <?php endif; ?>
                                    </tbody>
                                </table>
                            </div>

                            <!-- Loading indicator -->
                            <div id="logsLoading" class="text-center" style="display: none;">
                                <div class="spinner-border text-primary" role="status">
                                    <span class="sr-only">Loading...</span>
                                </div>
                                <p class="mt-2">Loading logs...</p>
                            </div>
                        </div>
                    </div>

                </div>
                <!-- /.container-fluid -->

            </div>
            <!-- End of Main Content -->

            <?php $this->load->view('admin/footer'); ?>
        </div>
        <!-- End of Content Wrapper -->

    </div>
    <!-- End of Page Wrapper -->

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>

    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>

    <!-- SweetAlert2 JavaScript -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <script>
        $(document).ready(function() {
            // Copy cron command to clipboard
            $('#copyCronCommand').on('click', function(e) {
                e.preventDefault();
                const command = $('#fullCronCommand').text();

                // Create a temporary textarea element
                const textarea = document.createElement('textarea');
                textarea.value = command;
                document.body.appendChild(textarea);

                // Select and copy the text
                textarea.select();
                document.execCommand('copy');

                // Remove the textarea
                document.body.removeChild(textarea);

                // Show a success message
                alert('Cron command copied to clipboard!');
            });

            // Delete log with confirmation
            $(document).on('click', '.delete-log', function() {
                const logId = $(this).data('id');

                Swal.fire({
                    title: 'Are you sure?',
                    text: 'Do you want to delete log #' + logId + '? This action cannot be undone.',
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonColor: '#d33',
                    cancelButtonColor: '#3085d6',
                    confirmButtonText: 'Yes, delete it!',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        // Show loading
                        Swal.fire({
                            title: 'Deleting...',
                            text: 'Please wait while we delete the log.',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading();
                            }
                        });

                        window.location.href = '<?php echo base_url('crontest/delete_log/'); ?>' + logId;
                    }
                });
            });

            // Email test form submission with SweetAlert loader
            $('.email-test-form').on('submit', function() {
                // Show SweetAlert loader
                Swal.fire({
                    title: 'Sending Email...',
                    text: 'Please wait while we send your test email.',
                    icon: 'info',
                    allowOutsideClick: false,
                    allowEscapeKey: false,
                    showConfirmButton: false,
                    didOpen: () => {
                        Swal.showLoading();
                    }
                });

                // Auto-close loader after 10 seconds (in case of redirect failure)
                setTimeout(function() {
                    Swal.close();
                }, 10000);
            });

            // SMS template form submission with AJAX
            $('.sms-template-form').on('submit', function(e) {
                e.preventDefault();

                var form = $(this);
                var action = form.data('action');
                var formData = {};

                // Collect form data
                form.find('input').each(function() {
                    var input = $(this);
                    if (input.attr('name')) {
                        formData[input.attr('name')] = input.val();
                    }
                });

                // Show loading
                Swal.fire({
                    title: 'Sending SMS...',
                    text: 'Please wait while we send the SMS',
                    allowOutsideClick: false,
                    didOpen: () => {
                        Swal.showLoading()
                    }
                });

                // Send AJAX request
                $.ajax({
                    url: '<?= base_url('smstest/') ?>' + action,
                    type: 'POST',
                    data: formData,
                    dataType: 'json',
                    success: function(response) {
                        if (response.success) {
                            Swal.fire({
                                icon: 'success',
                                title: 'Success!',
                                text: response.message,
                                timer: 3000,
                                showConfirmButton: false
                            });
                            form[0].reset(); // Reset form
                        } else {
                            Swal.fire({
                                icon: 'error',
                                title: 'Error!',
                                text: response.error
                            });
                        }
                    },
                    error: function() {
                        Swal.fire({
                            icon: 'error',
                            title: 'Error!',
                            text: 'An error occurred while sending SMS'
                        });
                    }
                });
            });

            // Auto-hide alerts after 5 seconds
            setTimeout(function() {
                $('.alert').fadeOut('slow');
            }, 5000);

            // Show SweetAlert for flash messages
            <?php if ($this->session->flashdata('success')): ?>
                Swal.fire({
                    title: 'Success!',
                    text: '<?php echo addslashes($this->session->flashdata('success')); ?>',
                    icon: 'success',
                    confirmButtonText: 'OK',
                    confirmButtonColor: '#28a745'
                });
            <?php endif; ?>

            <?php if ($this->session->flashdata('error')): ?>
                Swal.fire({
                    title: 'Error!',
                    text: '<?php echo addslashes($this->session->flashdata('error')); ?>',
                    icon: 'error',
                    confirmButtonText: 'OK',
                    confirmButtonColor: '#dc3545'
                });
            <?php endif; ?>

            // Date filtering functionality
            $('#filterLogs').on('click', function() {
                const dateFrom = $('#date_from').val();
                const dateTo = $('#date_to').val();

                if (!dateFrom || !dateTo) {
                    Swal.fire({
                        title: 'Missing Dates',
                        text: 'Please select both from and to dates.',
                        icon: 'warning',
                        confirmButtonText: 'OK'
                    });
                    return;
                }

                if (dateFrom > dateTo) {
                    Swal.fire({
                        title: 'Invalid Date Range',
                        text: 'From date cannot be later than to date.',
                        icon: 'error',
                        confirmButtonText: 'OK'
                    });
                    return;
                }

                filterLogsByDate(dateFrom, dateTo);
            });

            // Reset filter
            $('#resetFilter').on('click', function() {
                $('#date_from').val('');
                $('#date_to').val('');
                loadAllLogs();
            });

            // Quick filter buttons
            $('.quick-filter').on('click', function() {
                const days = $(this).data('days');
                const today = new Date();
                const fromDate = new Date();

                if (days === 1) {
                    fromDate.setDate(today.getDate());
                } else {
                    fromDate.setDate(today.getDate() - days + 1);
                }

                const fromDateStr = fromDate.toISOString().split('T')[0];
                const toDateStr = today.toISOString().split('T')[0];

                $('#date_from').val(fromDateStr);
                $('#date_to').val(toDateStr);

                filterLogsByDate(fromDateStr, toDateStr);
            });

            // Multi-select functionality
            $('#selectAllCheckbox').on('change', function() {
                const isChecked = $(this).is(':checked');
                $('.log-checkbox').prop('checked', isChecked);
                updateBulkActionsBar();
            });

            $(document).on('change', '.log-checkbox', function() {
                updateBulkActionsBar();

                // Update select all checkbox
                const totalCheckboxes = $('.log-checkbox').length;
                const checkedCheckboxes = $('.log-checkbox:checked').length;

                if (checkedCheckboxes === 0) {
                    $('#selectAllCheckbox').prop('indeterminate', false).prop('checked', false);
                } else if (checkedCheckboxes === totalCheckboxes) {
                    $('#selectAllCheckbox').prop('indeterminate', false).prop('checked', true);
                } else {
                    $('#selectAllCheckbox').prop('indeterminate', true);
                }
            });

            // Dropdown actions
            $('#selectAllLogs').on('click', function(e) {
                e.preventDefault();
                $('.log-checkbox').prop('checked', true);
                $('#selectAllCheckbox').prop('checked', true);
                updateBulkActionsBar();
            });

            $('#deselectAllLogs').on('click', function(e) {
                e.preventDefault();
                $('.log-checkbox').prop('checked', false);
                $('#selectAllCheckbox').prop('checked', false);
                updateBulkActionsBar();
            });

            $('#deleteSelectedLogs, #bulkDeleteLogs').on('click', function(e) {
                e.preventDefault();
                bulkDeleteLogs();
            });

            $('#deleteAllLogs, #deleteAllLogsBtn').on('click', function(e) {
                e.preventDefault();
                deleteAllLogs();
            });

            $('#cancelSelection').on('click', function() {
                $('.log-checkbox').prop('checked', false);
                $('#selectAllCheckbox').prop('checked', false);
                updateBulkActionsBar();
            });

            // Functions
            function updateBulkActionsBar() {
                const selectedCount = $('.log-checkbox:checked').length;
                $('#selectedCount').text(selectedCount);

                if (selectedCount > 0) {
                    $('#bulkActionsBar').show();
                } else {
                    $('#bulkActionsBar').hide();
                }
            }

            function filterLogsByDate(dateFrom, dateTo) {
                $('#logsLoading').show();
                $('#logsTableBody').hide();

                $.ajax({
                    url: '<?php echo base_url('crontest/filter_logs'); ?>',
                    type: 'POST',
                    data: {
                        date_from: dateFrom,
                        date_to: dateTo
                    },
                    dataType: 'json',
                    success: function(response) {
                        if (response.success) {
                            updateLogsTable(response.logs);
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message || 'Failed to filter logs. Please try again.',
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        Swal.fire({
                            title: 'Error!',
                            text: 'Failed to filter logs. Please try again.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    },
                    complete: function() {
                        $('#logsLoading').hide();
                        $('#logsTableBody').show();
                    }
                });
            }

            function loadAllLogs() {
                $('#logsLoading').show();
                $('#logsTableBody').hide();

                $.ajax({
                    url: '<?php echo base_url('crontest/get_all_logs'); ?>',
                    type: 'GET',
                    dataType: 'json',
                    success: function(response) {
                        if (response.success) {
                            updateLogsTable(response.logs);
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: response.message || 'Failed to load logs. Please try again.',
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        Swal.fire({
                            title: 'Error!',
                            text: 'Failed to load logs. Please try again.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    },
                    complete: function() {
                        $('#logsLoading').hide();
                        $('#logsTableBody').show();
                    }
                });
            }

            function updateLogsTable(logs) {
                let html = '';

                if (logs.length === 0) {
                    html = '<tr><td colspan="5" class="text-center">No logs found</td></tr>';
                } else {
                    logs.forEach(function(log) {
                        const preview = log.log_content.length > 100 ?
                            log.log_content.substring(0, 100) + '...' :
                            log.log_content;

                        const date = new Date(log.created_at);
                        const formattedDate = date.toLocaleDateString('en-US', {
                            month: 'short',
                            day: '2-digit',
                            year: 'numeric',
                            hour: '2-digit',
                            minute: '2-digit',
                            second: '2-digit'
                        });

                        html += `
                            <tr data-log-id="${log.id}">
                                <td>
                                    <div class="custom-control custom-checkbox">
                                        <input type="checkbox" class="custom-control-input log-checkbox" id="log_${log.id}" value="${log.id}">
                                        <label class="custom-control-label" for="log_${log.id}"></label>
                                    </div>
                                </td>
                                <td>${log.id}</td>
                                <td>${formattedDate}</td>
                                <td>${escapeHtml(preview)}</td>
                                <td>
                                    <a href="<?php echo base_url('crontest/view_log/'); ?>${log.id}" class="btn btn-info btn-sm mr-1" title="View Log">
                                        <i class="fas fa-eye"></i>
                                    </a>
                                    <button class="btn btn-danger btn-sm delete-log" data-id="${log.id}" title="Delete Log">
                                        <i class="fas fa-trash"></i>
                                    </button>
                                </td>
                            </tr>
                        `;
                    });
                }

                $('#logsTableBody').html(html);

                // Reset checkboxes
                $('#selectAllCheckbox').prop('checked', false).prop('indeterminate', false);
                updateBulkActionsBar();
            }

            function bulkDeleteLogs() {
                const selectedIds = $('.log-checkbox:checked').map(function() {
                    return $(this).val();
                }).get();

                if (selectedIds.length === 0) {
                    Swal.fire({
                        title: 'No Selection',
                        text: 'Please select logs to delete.',
                        icon: 'warning',
                        confirmButtonText: 'OK'
                    });
                    return;
                }

                Swal.fire({
                    title: 'Are you sure?',
                    text: `Do you want to delete ${selectedIds.length} selected log(s)? This action cannot be undone.`,
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonColor: '#d33',
                    cancelButtonColor: '#3085d6',
                    confirmButtonText: 'Yes, delete them!',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        // Show loading
                        Swal.fire({
                            title: 'Deleting...',
                            text: 'Please wait while we delete the selected logs.',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading();
                            }
                        });

                        $.ajax({
                            url: '<?php echo base_url('crontest/bulk_delete_logs'); ?>',
                            type: 'POST',
                            data: {
                                log_ids: selectedIds
                            },
                            dataType: 'json',
                            success: function(response) {
                                if (response.success) {
                                    Swal.fire({
                                        title: 'Deleted!',
                                        text: `${selectedIds.length} log(s) have been deleted successfully.`,
                                        icon: 'success',
                                        confirmButtonText: 'OK'
                                    }).then(() => {
                                        // Reload the current view
                                        const dateFrom = $('#date_from').val();
                                        const dateTo = $('#date_to').val();

                                        if (dateFrom && dateTo) {
                                            filterLogsByDate(dateFrom, dateTo);
                                        } else {
                                            loadAllLogs();
                                        }
                                    });
                                } else {
                                    Swal.fire({
                                        title: 'Error!',
                                        text: response.message || 'Failed to delete logs.',
                                        icon: 'error',
                                        confirmButtonText: 'OK'
                                    });
                                }
                            },
                            error: function() {
                                Swal.fire({
                                    title: 'Error!',
                                    text: 'Failed to delete logs. Please try again.',
                                    icon: 'error',
                                    confirmButtonText: 'OK'
                                });
                            }
                        });
                    }
                });
            }

            function deleteAllLogs() {
                Swal.fire({
                    title: 'Delete All Logs?',
                    text: 'Are you sure you want to delete ALL cron logs? This action cannot be undone and will permanently remove all log history.',
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonColor: '#d33',
                    cancelButtonColor: '#3085d6',
                    confirmButtonText: 'Yes, delete all logs!',
                    cancelButtonText: 'Cancel',
                    input: 'text',
                    inputPlaceholder: 'Type "DELETE ALL" to confirm',
                    inputValidator: (value) => {
                        if (value !== 'DELETE ALL') {
                            return 'Please type "DELETE ALL" to confirm deletion';
                        }
                    }
                }).then((result) => {
                    if (result.isConfirmed) {
                        // Show loading
                        Swal.fire({
                            title: 'Deleting All Logs...',
                            text: 'Please wait while we delete all cron logs.',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading();
                            }
                        });

                        $.ajax({
                            url: '<?php echo base_url('crontest/delete_all_logs'); ?>',
                            type: 'POST',
                            dataType: 'json',
                            success: function(response) {
                                if (response.success) {
                                    Swal.fire({
                                        title: 'All Logs Deleted!',
                                        text: `${response.deleted_count} log(s) have been permanently deleted.`,
                                        icon: 'success',
                                        confirmButtonText: 'OK'
                                    }).then(() => {
                                        // Reload the current view
                                        const dateFrom = $('#date_from').val();
                                        const dateTo = $('#date_to').val();

                                        if (dateFrom && dateTo) {
                                            filterLogsByDate(dateFrom, dateTo);
                                        } else {
                                            loadAllLogs();
                                        }
                                    });
                                } else {
                                    Swal.fire({
                                        title: 'Error!',
                                        text: response.message || 'Failed to delete all logs.',
                                        icon: 'error',
                                        confirmButtonText: 'OK'
                                    });
                                }
                            },
                            error: function() {
                                Swal.fire({
                                    title: 'Error!',
                                    text: 'Failed to delete all logs. Please try again.',
                                    icon: 'error',
                                    confirmButtonText: 'OK'
                                });
                            }
                        });
                    }
                });
            }

            function escapeHtml(text) {
                const map = {
                    '&': '&amp;',
                    '<': '&lt;',
                    '>': '&gt;',
                    '"': '&quot;',
                    "'": '&#039;'
                };
                return text.replace(/[&<>"']/g, function(m) { return map[m]; });
            }
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
