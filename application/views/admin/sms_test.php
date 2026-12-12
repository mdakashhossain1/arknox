<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?= $title ?></title>
    <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.1.3/dist/css/bootstrap.min.css" rel="stylesheet">
    <link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.0.0/css/all.min.css" rel="stylesheet">
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
</head>
<body>
    <div class="container mt-5">
        <div class="row">
            <div class="col-12">
                <h1 class="mb-4"><i class="fas fa-sms"></i> SMS Test Interface</h1>
                
                <div class="alert alert-info">
                    <h6 class="alert-heading"><i class="fas fa-info-circle"></i> Fast2SMS DLT Template Testing</h6>
                    <p class="mb-0">This interface allows you to test SMS templates using Fast2SMS DLT route with template IDs.</p>
                </div>

                <!-- Birthday Wish SMS -->
                <div class="card mb-4">
                    <div class="card-header">
                        <h5><i class="fas fa-birthday-cake"></i> Birthday Wish SMS (Template ID: 197635)</h5>
                    </div>
                    <div class="card-body">
                        <form id="birthdayForm">
                            <div class="row">
                                <div class="col-md-6">
                                    <div class="mb-3">
                                        <label for="birthday_phone" class="form-label">Phone Number</label>
                                        <input type="text" class="form-control" id="birthday_phone" placeholder="9876543210" required>
                                    </div>
                                </div>
                                <div class="col-md-6">
                                    <div class="mb-3">
                                        <label for="birthday_username" class="form-label">Username</label>
                                        <input type="text" class="form-control" id="birthday_username" placeholder="John" required>
                                    </div>
                                </div>
                            </div>
                            <button type="submit" class="btn btn-primary">
                                <i class="fas fa-paper-plane"></i> Send Birthday Wish SMS
                            </button>
                        </form>
                    </div>
                </div>

                <!-- Thank You Shopping SMS -->
                <div class="card mb-4">
                    <div class="card-header">
                        <h5><i class="fas fa-shopping-cart"></i> Thank You Shopping SMS (Template ID: 197636)</h5>
                    </div>
                    <div class="card-body">
                        <form id="shoppingForm">
                            <div class="row">
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="shopping_phone" class="form-label">Phone Number</label>
                                        <input type="text" class="form-control" id="shopping_phone" placeholder="9876543210" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="shopping_username" class="form-label">Username</label>
                                        <input type="text" class="form-control" id="shopping_username" placeholder="John" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="shopping_amount" class="form-label">Amount</label>
                                        <input type="text" class="form-control" id="shopping_amount" placeholder="1250" required>
                                    </div>
                                </div>
                            </div>
                            <button type="submit" class="btn btn-success">
                                <i class="fas fa-paper-plane"></i> Send Thank You SMS
                            </button>
                        </form>
                    </div>
                </div>

                <!-- Payment Failed SMS -->
                <div class="card mb-4">
                    <div class="card-header">
                        <h5><i class="fas fa-exclamation-triangle text-danger"></i> Payment Failed SMS (Template ID: 197637)</h5>
                    </div>
                    <div class="card-body">
                        <form id="paymentFailedForm">
                            <div class="row">
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="failed_phone" class="form-label">Phone Number</label>
                                        <input type="text" class="form-control" id="failed_phone" placeholder="9876543210" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="failed_username" class="form-label">Username</label>
                                        <input type="text" class="form-control" id="failed_username" placeholder="John" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="failed_amount" class="form-label">Amount</label>
                                        <input type="text" class="form-control" id="failed_amount" placeholder="1250" required>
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
                <div class="card mb-4">
                    <div class="card-header">
                        <h5><i class="fas fa-check-circle text-success"></i> Project Payment Received SMS (Template ID: 197638)</h5>
                    </div>
                    <div class="card-body">
                        <form id="projectPaymentForm">
                            <div class="row">
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="project_phone" class="form-label">Phone Number</label>
                                        <input type="text" class="form-control" id="project_phone" placeholder="9876543210" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="project_username" class="form-label">Username</label>
                                        <input type="text" class="form-control" id="project_username" placeholder="John" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="project_amount" class="form-label">Amount</label>
                                        <input type="text" class="form-control" id="project_amount" placeholder="1250" required>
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
                <div class="card mb-4">
                    <div class="card-header">
                        <h5><i class="fas fa-clock text-warning"></i> Pending Payment SMS (Template ID: 197639)</h5>
                    </div>
                    <div class="card-body">
                        <form id="pendingPaymentForm">
                            <div class="row">
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="pending_phone" class="form-label">Phone Number</label>
                                        <input type="text" class="form-control" id="pending_phone" placeholder="9876543210" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="pending_username" class="form-label">Username</label>
                                        <input type="text" class="form-control" id="pending_username" placeholder="John" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="pending_amount" class="form-label">Amount</label>
                                        <input type="text" class="form-control" id="pending_amount" placeholder="1250" required>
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
                <div class="card mb-4">
                    <div class="card-header">
                        <h5><i class="fas fa-key"></i> OTP Template SMS (Template ID: 197640)</h5>
                    </div>
                    <div class="card-body">
                        <form id="otpTemplateForm">
                            <div class="row">
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="otp_phone" class="form-label">Phone Number</label>
                                        <input type="text" class="form-control" id="otp_phone" placeholder="9876543210" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="otp_username" class="form-label">Username</label>
                                        <input type="text" class="form-control" id="otp_username" placeholder="John" required>
                                    </div>
                                </div>
                                <div class="col-md-4">
                                    <div class="mb-3">
                                        <label for="otp_code" class="form-label">OTP (optional - auto-generated)</label>
                                        <input type="text" class="form-control" id="otp_code" placeholder="123456">
                                    </div>
                                </div>
                            </div>
                            <button type="submit" class="btn btn-info">
                                <i class="fas fa-paper-plane"></i> Send OTP Template SMS
                            </button>
                        </form>
                    </div>
                </div>

            </div>
        </div>
    </div>

    <script src="https://cdn.jsdelivr.net/npm/bootstrap@5.1.3/dist/js/bootstrap.bundle.min.js"></script>
    <script src="https://code.jquery.com/jquery-3.6.0.min.js"></script>
    <script>
        $(document).ready(function() {
            // Birthday wish form
            $('#birthdayForm').on('submit', function(e) {
                e.preventDefault();
                sendSMS('test_birthday_wish', {
                    phone: $('#birthday_phone').val(),
                    username: $('#birthday_username').val()
                });
            });

            // Thank you shopping form
            $('#shoppingForm').on('submit', function(e) {
                e.preventDefault();
                sendSMS('test_thank_you_shopping', {
                    phone: $('#shopping_phone').val(),
                    username: $('#shopping_username').val(),
                    amount: $('#shopping_amount').val()
                });
            });

            // Payment failed form
            $('#paymentFailedForm').on('submit', function(e) {
                e.preventDefault();
                sendSMS('test_payment_failed', {
                    phone: $('#failed_phone').val(),
                    username: $('#failed_username').val(),
                    amount: $('#failed_amount').val()
                });
            });

            // Project payment form
            $('#projectPaymentForm').on('submit', function(e) {
                e.preventDefault();
                sendSMS('test_project_payment_received', {
                    phone: $('#project_phone').val(),
                    username: $('#project_username').val(),
                    amount: $('#project_amount').val()
                });
            });

            // Pending payment form
            $('#pendingPaymentForm').on('submit', function(e) {
                e.preventDefault();
                sendSMS('test_pending_payment', {
                    phone: $('#pending_phone').val(),
                    username: $('#pending_username').val(),
                    amount: $('#pending_amount').val()
                });
            });

            // OTP template form
            $('#otpTemplateForm').on('submit', function(e) {
                e.preventDefault();
                sendSMS('test_otp_template', {
                    phone: $('#otp_phone').val(),
                    username: $('#otp_username').val(),
                    otp: $('#otp_code').val()
                });
            });

            function sendSMS(action, data) {
                $.ajax({
                    url: '<?= base_url('smstest/') ?>' + action,
                    type: 'POST',
                    data: data,
                    dataType: 'json',
                    beforeSend: function() {
                        Swal.fire({
                            title: 'Sending SMS...',
                            text: 'Please wait while we send the SMS',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading()
                            }
                        });
                    },
                    success: function(response) {
                        if (response.success) {
                            Swal.fire({
                                icon: 'success',
                                title: 'Success!',
                                text: response.message,
                                timer: 3000,
                                showConfirmButton: false
                            });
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
            }
        });
    </script>
</body>
</html>
