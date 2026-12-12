<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="">
    <meta name="author" content="">

    <title><?php echo $title; ?></title>

    <!-- Custom fonts for this template-->
    <link href="<?php echo base_url('assets/admin/vendor/fontawesome-free/css/all.min.css'); ?>" rel="stylesheet" type="text/css">
    <link href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i" rel="stylesheet">

    <!-- Custom styles for this template-->
    <link href="<?php echo base_url('assets/admin/css/sb-admin-2.min.css'); ?>" rel="stylesheet">
    
    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <style>
        .email-testing-card {
            border-left: 4px solid #F25C05;
        }
        
        .template-info {
            background: linear-gradient(135deg, #f8f9fc 0%, #e3e6f0 100%);
            border-radius: 8px;
            padding: 15px;
            margin-bottom: 20px;
        }
        
        .template-description {
            font-size: 14px;
            color: #5a5c69;
            margin-bottom: 0;
        }
        
        .btn-send-email {
            background: linear-gradient(135deg, #F25C05 0%, #FF5C00 100%);
            border: none;
            color: white;
            font-weight: 600;
            padding: 12px 30px;
            border-radius: 25px;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
            transition: all 0.3s ease;
        }
        
        .btn-send-email:hover {
            transform: translateY(-2px);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.4);
            color: white;
        }
        
        .btn-send-email:disabled {
            background: #6c757d;
            transform: none;
            box-shadow: none;
        }
        
        .form-control:focus {
            border-color: #F25C05;
            box-shadow: 0 0 0 0.2rem rgba(242, 92, 5, 0.25);
        }
        
        .loading-spinner {
            display: none;
            margin-left: 10px;
        }
        
        .template-preview {
            background: #f8f9fc;
            border: 1px solid #e3e6f0;
            border-radius: 8px;
            padding: 15px;
            margin-top: 15px;
        }
        
        .sample-data-item {
            background: white;
            border: 1px solid #e3e6f0;
            border-radius: 6px;
            padding: 8px 12px;
            margin: 5px 0;
            font-size: 13px;
        }
        
        .sample-data-label {
            font-weight: 600;
            color: #F25C05;
        }
    </style>
</head>

<body id="page-top">

    <!-- Page Wrapper -->
    <div id="wrapper">

        <!-- Sidebar -->
        <?php $this->load->view('admin/sidebar'); ?>
        <!-- End of Sidebar -->

        <!-- Content Wrapper -->
        <div id="content-wrapper" class="d-flex flex-column">

            <!-- Main Content -->
            <div id="content">

                <!-- Topbar -->
                <?php $this->load->view('admin/topnav'); ?>
                <!-- End of Topbar -->

                <!-- Begin Page Content -->
                <div class="container-fluid">

                    <!-- Page Heading -->
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">
                            <i class="fas fa-envelope-open-text text-primary"></i>
                            Email Template Testing
                        </h1>
                        <div class="text-muted">
                            <i class="fas fa-info-circle"></i>
                            Test email templates with sample data
                        </div>
                    </div>

                    <!-- Email Testing Card -->
                    <div class="row">
                        <div class="col-lg-8">
                            <div class="card shadow mb-4 email-testing-card">
                                <div class="card-header py-3">
                                    <h6 class="m-0 font-weight-bold text-primary">
                                        <i class="fas fa-paper-plane"></i>
                                        Send Test Email
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <form id="emailTestForm">
                                        <!-- Template Selection -->
                                        <div class="form-group">
                                            <label for="template" class="font-weight-bold">
                                                <i class="fas fa-file-alt text-info"></i>
                                                Select Email Template
                                            </label>
                                            <select class="form-control" id="template" name="template" required>
                                                <option value="">-- Choose a template --</option>
                                                <?php foreach ($email_templates as $key => $name): ?>
                                                    <option value="<?php echo $key; ?>"><?php echo $name; ?></option>
                                                <?php endforeach; ?>
                                            </select>
                                        </div>

                                        <!-- Recipient Email -->
                                        <div class="form-group">
                                            <label for="recipient_email" class="font-weight-bold">
                                                <i class="fas fa-at text-success"></i>
                                                Recipient Email Address
                                            </label>
                                            <input type="email" class="form-control" id="recipient_email" name="recipient_email" 
                                                   placeholder="Enter email address to receive test email" required>
                                            <small class="form-text text-muted">
                                                <i class="fas fa-shield-alt"></i>
                                                This email will receive the test message with sample data
                                            </small>
                                        </div>

                                        <!-- Template Info Display -->
                                        <div id="templateInfo" class="template-info" style="display: none;">
                                            <h6 class="font-weight-bold text-primary mb-2">
                                                <i class="fas fa-info-circle"></i>
                                                Template Information
                                            </h6>
                                            <p id="templateDescription" class="template-description"></p>
                                            
                                            <div id="sampleDataPreview" class="template-preview" style="display: none;">
                                                <h6 class="font-weight-bold text-secondary mb-2">
                                                    <i class="fas fa-database"></i>
                                                    Sample Data Preview
                                                </h6>
                                                <div id="sampleDataContainer"></div>
                                            </div>
                                        </div>

                                        <!-- Send Button -->
                                        <div class="form-group text-center mt-4">
                                            <button type="submit" class="btn btn-send-email" id="sendEmailBtn">
                                                <i class="fas fa-paper-plane"></i>
                                                Send Test Email
                                                <div class="spinner-border spinner-border-sm loading-spinner" role="status">
                                                    <span class="sr-only">Loading...</span>
                                                </div>
                                            </button>

                                            <button type="button" class="btn btn-outline-info ml-3" id="testConfigBtn">
                                                <i class="fas fa-cog"></i>
                                                Test Email Config
                                            </button>
                                        </div>
                                    </form>
                                </div>
                            </div>
                        </div>

                        <!-- Instructions Card -->
                        <div class="col-lg-4">
                            <div class="card shadow mb-4">
                                <div class="card-header py-3">
                                    <h6 class="m-0 font-weight-bold text-success">
                                        <i class="fas fa-question-circle"></i>
                                        How to Use
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <div class="mb-3">
                                        <h6 class="font-weight-bold text-primary">
                                            <i class="fas fa-list-ol"></i>
                                            Steps:
                                        </h6>
                                        <ol class="small">
                                            <li>Select an email template from the dropdown</li>
                                            <li>Enter the recipient's email address</li>
                                            <li>Review the sample data that will be used</li>
                                            <li>Click "Send Test Email" to send</li>
                                        </ol>
                                    </div>
                                    
                                    <div class="mb-3">
                                        <h6 class="font-weight-bold text-warning">
                                            <i class="fas fa-exclamation-triangle"></i>
                                            Important Notes:
                                        </h6>
                                        <ul class="small">
                                            <li>All emails use realistic sample data</li>
                                            <li>No real user data is accessed</li>
                                            <li>Perfect for testing email design and delivery</li>
                                            <li>Check your spam folder if email doesn't arrive</li>
                                        </ul>
                                    </div>
                                    
                                    <div class="alert alert-info small">
                                        <i class="fas fa-lightbulb"></i>
                                        <strong>Tip:</strong> Use your own email address to see exactly how the emails look to recipients.
                                    </div>

                                    <div class="alert alert-warning small">
                                        <i class="fas fa-exclamation-triangle"></i>
                                        <strong>Email Issues?</strong> Use the "Test Email Config" button to verify your email server settings are working properly.
                                    </div>
                                </div>
                            </div>

                            <!-- Available Templates Card -->
                            <div class="card shadow mb-4">
                                <div class="card-header py-3">
                                    <h6 class="m-0 font-weight-bold text-info">
                                        <i class="fas fa-envelope"></i>
                                        Available Templates
                                    </h6>
                                </div>
                                <div class="card-body">
                                    <div class="small">
                                        <?php foreach ($email_templates as $key => $name): ?>
                                            <div class="mb-2">
                                                <i class="fas fa-check-circle text-success"></i>
                                                <?php echo $name; ?>
                                            </div>
                                        <?php endforeach; ?>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                </div>
                <!-- /.container-fluid -->

            </div>
            <!-- End of Main Content -->

            <!-- Footer -->
            <?php $this->load->view('admin/footer'); ?>
            <!-- End of Footer -->

        </div>
        <!-- End of Content Wrapper -->

    </div>
    <!-- End of Page Wrapper -->

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>

    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url('assets/admin/vendor/jquery/jquery.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js'); ?>"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url('assets/admin/vendor/jquery-easing/jquery.easing.min.js'); ?>"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url('assets/admin/js/sb-admin-2.min.js'); ?>"></script>

    <script>
        $(document).ready(function() {
            // Template descriptions and sample data
            const templateInfo = {
                'project_created_notification': {
                    description: 'Sent to users when a new project is created by admin. Contains project details, payment schedule, and timeline.',
                    sampleData: {
                        'Project Name': 'E-Commerce Website Development',
                        'Project Price': '₹50,000',
                        'Payment Method': 'Installments',
                        'Start Date': new Date().toLocaleDateString(),
                        'Payment Periods': '3 installments'
                    }
                },
                'password_reset_email': {
                    description: 'Sent when user requests password reset. Contains OTP code and expiry information.',
                    sampleData: {
                        'OTP Code': '123456',
                        'Expiry Time': '10 minutes',
                        'User Name': 'John Doe'
                    }
                },
                'payment_confirmation': {
                    description: 'Sent after successful payment. Contains transaction details and invoice information.',
                    sampleData: {
                        'Transaction ID': 'TXN' + Date.now(),
                        'Amount': '₹15,000',
                        'GST (18%)': '₹2,288.14',
                        'Project': 'E-Commerce Website Development'
                    }
                },
                'birthday_template': {
                    description: 'Automated birthday wishes sent to users on their birthday.',
                    sampleData: {
                        'User Name': 'John Doe',
                        'Message': 'Happy Birthday wishes with festive design'
                    }
                },
                'welcome_email': {
                    description: 'Sent to new users after registration. Welcome message with company information.',
                    sampleData: {
                        'User Name': 'John',
                        'Content': 'Welcome message and company introduction'
                    }
                },
                'email_verification_otp': {
                    description: 'Sent for email verification during registration or email change.',
                    sampleData: {
                        'OTP Code': '654321',
                        'Expiry Time': '15 minutes',
                        'User Name': 'John Doe'
                    }
                },
                'pending_payment_reminder': {
                    description: 'Automated reminder for pending payments. Sent before due dates.',
                    sampleData: {
                        'Project': 'E-Commerce Website Development',
                        'Payment Label': '2nd Week Payment',
                        'Amount': '₹20,000',
                        'Days Remaining': '3 days'
                    }
                },
                'store_purchase_confirmation': {
                    description: 'Sent after successful store product purchase. Contains download links.',
                    sampleData: {
                        'Product': 'Premium Website Template',
                        'Order Number': 'ORD-' + new Date().toISOString().slice(0,10).replace(/-/g,''),
                        'Amount': '₹2,999',
                        'Download Link': 'Included'
                    }
                }
            };

            // Handle template selection
            $('#template').change(function() {
                const selectedTemplate = $(this).val();
                
                if (selectedTemplate && templateInfo[selectedTemplate]) {
                    const info = templateInfo[selectedTemplate];
                    
                    $('#templateDescription').text(info.description);
                    $('#templateInfo').show();
                    
                    // Show sample data
                    let sampleDataHtml = '';
                    for (const [key, value] of Object.entries(info.sampleData)) {
                        sampleDataHtml += `
                            <div class="sample-data-item">
                                <span class="sample-data-label">${key}:</span> ${value}
                            </div>
                        `;
                    }
                    
                    $('#sampleDataContainer').html(sampleDataHtml);
                    $('#sampleDataPreview').show();
                } else {
                    $('#templateInfo').hide();
                    $('#sampleDataPreview').hide();
                }
            });

            // Handle form submission
            $('#emailTestForm').submit(function(e) {
                e.preventDefault();
                
                const template = $('#template').val();
                const recipientEmail = $('#recipient_email').val();
                
                if (!template || !recipientEmail) {
                    Swal.fire({
                        title: 'Missing Information',
                        text: 'Please select a template and enter recipient email.',
                        icon: 'warning',
                        confirmButtonText: 'OK'
                    });
                    return;
                }
                
                // Show loading state
                $('#sendEmailBtn').prop('disabled', true);
                $('.loading-spinner').show();
                
                // Send AJAX request
                $.ajax({
                    url: '<?php echo base_url('admin/send_template_test_email'); ?>',
                    type: 'POST',
                    data: {
                        template: template,
                        recipient_email: recipientEmail
                    },
                    dataType: 'json',
                    success: function(response) {
                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Email Sent!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'Great!'
                            });
                        } else {
                            Swal.fire({
                                title: 'Error',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        Swal.fire({
                            title: 'Error',
                            text: 'Failed to send email. Please try again.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    },
                    complete: function() {
                        // Hide loading state
                        $('#sendEmailBtn').prop('disabled', false);
                        $('.loading-spinner').hide();
                    }
                });
            });

            // Handle email configuration test
            $('#testConfigBtn').click(function() {
                const recipientEmail = $('#recipient_email').val();

                if (!recipientEmail) {
                    Swal.fire({
                        title: 'Email Required',
                        text: 'Please enter recipient email address first.',
                        icon: 'warning',
                        confirmButtonText: 'OK'
                    });
                    return;
                }

                // Show loading state
                $(this).prop('disabled', true).html('<i class="fas fa-spinner fa-spin"></i> Testing...');

                // Send AJAX request
                $.ajax({
                    url: '<?php echo base_url('admin/test_email_config'); ?>',
                    type: 'POST',
                    data: {
                        recipient_email: recipientEmail
                    },
                    dataType: 'json',
                    success: function(response) {
                        if (response.status === 'success') {
                            Swal.fire({
                                title: 'Configuration Test Passed!',
                                text: response.message,
                                icon: 'success',
                                confirmButtonText: 'Great!'
                            });
                        } else {
                            Swal.fire({
                                title: 'Configuration Test Failed',
                                text: response.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function() {
                        Swal.fire({
                            title: 'Error',
                            text: 'Failed to test email configuration. Please try again.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    },
                    complete: function() {
                        // Reset button state
                        $('#testConfigBtn').prop('disabled', false).html('<i class="fas fa-cog"></i> Test Email Config');
                    }
                });
            });
        });
    </script>

</body>

</html>
