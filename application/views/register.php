<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

<!DOCTYPE html>
<html lang="en">

<head>
    <!-- Meta Tags -->
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo $title; ?></title>

    <!-- Custom Styles -->
    <style>
        .password-container {
            position: relative;
        }

        .password-toggle {
            position: absolute;
            right: 10px;
            top: 50%;
            transform: translateY(-50%);
            cursor: pointer;
            color: #b8b8b8;
            font-size: 1.2rem;
        }

        input[type=file]::file-selector-button {
            margin-right: 20px;
            border: none;
            background: #ff6b00;
            padding: 10px 20px;
            border-radius: 10px;
            color: #fff;
            cursor: pointer;
            transition: background .2s ease-in-out;
        }

        input[type=file]::file-selector-button:hover {
            background: #0d45a5;
        }

        .slidercaptcha {
            margin: 0 auto;
            width: 314px;
            height: 286px;
            border-radius: 4px;
            box-shadow: 0 0 10px rgba(0, 0, 0, 0.125);
            margin-top: 5px;
        }

        .slidercaptcha .card-body {
            padding: 1rem;
        }

        .slidercaptcha canvas:first-child {
            border-radius: 4px;
            border: 1px solid #e6e8eb;
        }

        .slidercaptcha.card .card-header {
            background-image: none;
            background-color: rgba(0, 0, 0, 0.03);
        }

        .refreshIcon {
            top: -54px;
        }

        .text-danger {
            color: red;
            font-size: 0.9em;
        }

        #passwordRequirements li {
            display: flex;
            align-items: center;
        }

        #passwordRequirements li i {
            margin-right: 8px;
        }

        #passwordRequirements li.text-success {
            color: green;
        }

        #passwordRequirements li.text-danger {
            color: red;
        }

        .modal-backdrop.show {
            opacity: 0.5;
        }

        /* Phone Input and OTP Verification Styles */
        .phone-input-group .input-group-prepend .input-group-text {
            border-radius: 50px 0 0 50px;
            background-color: #f8f9fa;
            border-color: #ced4da;
        }

        .phone-input-group .form-control {
            border-radius: 0;
            border-left: 0;
            border-right: 0;
        }

        .phone-input-group .input-group-append .btn {
            border-radius: 0 50px 50px 0;
            border-left: 0;
        }

        #otpVerificationGroup {
            animation: slideDown 0.3s ease-in-out;
        }

        @keyframes slideDown {
            from {
                opacity: 0;
                transform: translateY(-10px);
            }
            to {
                opacity: 1;
                transform: translateY(0);
            }
        }

        .phone-verified {
            border-color: #28a745 !important;
            background-color: #f8fff9 !important;
        }

        .otp-timer {
            font-weight: bold;
        }

        /* OTP Input Group Styles */
        .otp-input-group .form-control {
            border-radius: 50px 0 0 50px;
        }

        .otp-input-group .btn {
            border-radius: 0 50px 50px 0;
        }

        /* Email Input and OTP Verification Styles */
        .email-input-group .form-control {
            border-radius: 50px 0 0 50px;
        }

        .email-input-group .input-group-append .btn {
            border-radius: 0 50px 50px 0;
            border-left: 0;
        }

        #emailOtpVerificationGroup {
            animation: slideDown 0.3s ease-in-out;
        }

        .email-verified {
            border-color: #28a745 !important;
            background-color: #f8fff9 !important;
        }

        /* Email OTP Input Group Styles */
        .email-otp-input-group .form-control {
            border-radius: 50px 0 0 50px;
        }

        .email-otp-input-group .btn {
            border-radius: 0 50px 50px 0;
        }
    </style>

    <!-- Stylesheets -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link rel="stylesheet" href="<?php echo base_url(); ?>assets/css/slidercaptcha.min.css" />
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@10/dist/sweetalert2.min.css">

    <!-- zxcvbn Library for Password Strength -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/zxcvbn/4.4.2/zxcvbn.js"></script>

    <!-- Phone OTP Handler - Centralized Module -->
    <script src="<?php echo base_url('assets/js/phone-otp-handler.js'); ?>"></script>

    <?php $this->view('headtop'); ?>

    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
</head>

<body class="bg-gradient-primary">
    <div class="container">
        <!-- Registration Card -->
        <div class="card o-hidden border-0 shadow-lg my-5">
            <div class="card-body p-0">
                <div class="row">
                    <!-- Left Image (Visible on Large Screens) -->
                    <div class="col-lg-5 d-none d-lg-block">
                        <img src="<?php echo base_url(); ?>assets/admin/img/login.png" alt="Login Image"
                            class="img-fluid" style="margin-top: 20vh;">
                    </div>
                    <!-- Registration Form -->
                    <div class="col-lg-7">
                        <div class="p-5">
                            <!-- Form Header -->
                            <div class="text-center">
                                <h1 class="h4 text-gray-900 mb-4">Create an Account!</h1>
                            </div>
                            <!-- Registration Form -->
                            <form class="user" action="<?php echo base_url('auth/register_user'); ?>" method="post"
                                id="registrationForm" enctype="multipart/form-data">
                                <!-- CSRF Token -->
                                <input type="hidden" name="<?php echo $this->security->get_csrf_token_name(); ?>"
                                    value="<?php echo $this->security->get_csrf_hash(); ?>">

                                <!-- First and Last Name -->
                                <div class="form-group row">
                                    <div class="col-sm-6 mb-3 mb-sm-0">
                                        <input type="text" class="form-control form-control-user" id="exampleFirstName"
                                            name="exampleFirstName" placeholder="First Name" required>
                                    </div>
                                    <div class="col-sm-6">
                                        <input type="text" class="form-control form-control-user" id="exampleLastName"
                                            name="exampleLastName" placeholder="Last Name" required>
                                    </div>
                                </div>

                                <!-- Username -->
                                <div class="form-group">
                                    <input type="text" class="form-control form-control-user" id="exampleUsername"
                                        name="exampleUsername" placeholder="Username will be generated" readonly
                                        required hidden>
                                    <span id="usernameError" class="text-danger"></span>
                                </div>

                                <!-- Email Address -->
                                <div class="form-group">
                                    <div class="input-group email-input-group">
                                        <input type="email" class="form-control form-control-user" id="exampleInputEmail"
                                            name="exampleInputEmail" placeholder="Email Address" maxlength="50" required>
                                        <div class="input-group-append">
                                            <button type="button" class="btn btn-outline-primary" id="sendEmailOtpBtn" disabled>
                                                <span id="sendEmailOtpText">Send OTP</span>
                                                <span id="sendEmailOtpSpinner" class="spinner-border spinner-border-sm d-none" role="status"></span>
                                            </button>
                                        </div>
                                    </div>
                                    <span id="emailError" class="text-danger"></span>
                                </div>

                                <!-- Email OTP Verification -->
                                <div class="form-group" id="emailOtpVerificationGroup" style="display: none;">
                                    <div class="input-group email-otp-input-group">
                                        <input type="text" class="form-control form-control-user" id="emailOtp" name="emailOtp"
                                            placeholder="Enter 6-digit OTP" maxlength="6" pattern="[0-9]{6}">
                                        <div class="input-group-append">
                                            <button type="button" class="btn btn-success" id="verifyEmailOtpBtn">
                                                <span id="verifyEmailOtpText">Verify</span>
                                                <span id="verifyEmailOtpSpinner" class="spinner-border spinner-border-sm d-none" role="status"></span>
                                            </button>
                                        </div>
                                    </div>
                                    <span id="emailOtpError" class="text-danger"></span>
                                    <small class="text-muted">
                                        Didn't receive OTP? <a href="#" id="resendEmailOtpLink">Resend OTP</a>
                                        <span id="emailOtpTimer" class="text-info"></span>
                                    </small>
                                </div>

                                <!-- Hidden field to track email verification status -->
                                <input type="hidden" id="emailVerified" name="emailVerified" value="0">

                                <!-- Phone Number -->
                                <div class="form-group">
                                    <div class="input-group phone-input-group">
                                        <div class="input-group-prepend">
                                            <span class="input-group-text">+91</span>
                                        </div>
                                        <input type="tel" class="form-control form-control-user" id="phone" name="phone"
                                            placeholder="Enter 10-digit mobile number" maxlength="10" pattern="[0-9]{10}" required>
                                        <div class="input-group-append">
                                            <button type="button" class="btn btn-outline-primary" id="sendOtpBtn" disabled>
                                                <span id="sendOtpText">Send OTP</span>
                                                <span id="sendOtpSpinner" class="spinner-border spinner-border-sm d-none" role="status"></span>
                                            </button>
                                        </div>
                                    </div>
                                    <span id="phoneError" class="text-danger"></span>
                                </div>

                                <!-- OTP Verification -->
                                <div class="form-group" id="otpVerificationGroup" style="display: none;">
                                    <div class="input-group otp-input-group">
                                        <input type="text" class="form-control form-control-user" id="phoneOtp" name="phoneOtp"
                                            placeholder="Enter 6-digit OTP" maxlength="6" pattern="[0-9]{6}">
                                        <div class="input-group-append">
                                            <button type="button" class="btn btn-success" id="verifyOtpBtn">
                                                <span id="verifyOtpText">Verify</span>
                                                <span id="verifyOtpSpinner" class="spinner-border spinner-border-sm d-none" role="status"></span>
                                            </button>
                                        </div>
                                    </div>
                                    <span id="otpError" class="text-danger"></span>
                                    <small class="text-muted">
                                        Didn't receive OTP? <a href="#" id="resendOtpLink">Resend OTP</a>
                                        <span id="otpTimer" class="text-info"></span>
                                    </small>
                                </div>

                                <!-- Hidden field to track phone verification status -->
                                <input type="hidden" id="phoneVerified" name="phoneVerified" value="0">

                                <!-- Password and Repeat Password -->
                                <div class="form-group row">
                                    <!-- Password Field -->
                                    <div class="col-sm-6 mb-3 mb-sm-0">
                                        <div class="password-container">
                                            <input type="password" class="form-control form-control-user"
                                                id="exampleInputPassword" name="exampleInputPassword"
                                                placeholder="Password" required>
                                            <span class="password-toggle"
                                                onclick="togglePasswordVisibility('exampleInputPassword', this)">
                                                <i class="fas fa-eye"></i>
                                            </span>
                                            <small id="passwordError" class="text-danger"></small>
                                        </div>
                                        <!-- Password Strength Meter -->
                                        <small id="passwordStrengthText" class="text-muted"></small>
                                        <div id="passwordStrengthMeter">
                                            <progress value="0" max="4" id="passwordStrengthProgress"
                                                style="width: 100%;"></progress>
                                        </div>
                                        <!-- Password Requirements -->
                                        <ul id="passwordRequirements" class="list-unstyled mt-2" aria-live="polite">
                                            <li id="length" class="text-danger"><i class="fas fa-times mr-2"></i>8-20
                                                characters</li>
                                            <li id="uppercase" class="text-danger"><i class="fas fa-times mr-2"></i>At
                                                least one uppercase letter</li>
                                            <li id="digit" class="text-danger"><i class="fas fa-times mr-2"></i>At least
                                                one digit</li>
                                            <!-- Additional requirements can be added here -->
                                        </ul>
                                    </div>
                                    <!-- Repeat Password Field -->
                                    <div class="col-sm-6">
                                        <div class="password-container">
                                            <input type="password" class="form-control form-control-user"
                                                id="exampleRepeatPassword" name="exampleRepeatPassword"
                                                placeholder="Repeat Password" required>
                                            <span class="password-toggle"
                                                onclick="togglePasswordVisibility('exampleRepeatPassword', this)">
                                                <i class="fas fa-eye"></i>
                                            </span>
                                        </div>
                                    </div>
                                </div>

                                <!-- Terms and Conditions Checkbox -->
                                <div class="form-group">
                                    <div class="custom-control custom-checkbox small">
                                        <input type="checkbox" class="custom-control-input" id="termsCheckbox" required>
                                        <label class="custom-control-label" for="termsCheckbox">
                                            I agree to the <a href="<?php echo base_url(); ?>terms">Terms and
                                                Conditions</a>
                                        </label>
                                    </div>
                                </div>

                                <!-- Register Button -->
                                <button type="submit" class="btn btn-primary btn-user btn-block" id="registerButton"
                                    disabled>
                                    Register Account
                                </button>

                                <!-- Divider -->
                                <div class="text-center my-2" style="position: relative; margin: 10px 0;">
                                    <span
                                        style="position: relative; padding: 0 10px; background: #fff; z-index: 1; font-size: 14px;">or</span>
                                    <hr
                                        style="position: absolute; top: 50%; left: 0; width: 100%; border: none; border-top: 1px solid #ddd; z-index: 0; margin: 0;">
                                </div>

                                <!-- Social Register Buttons -->
                                <a href="<?= base_url('googlelogin'); ?>" class="btn btn-google btn-user btn-block">
                                    <i class="fab fa-google fa-fw"></i> Login with Google
                                </a>
                                
                            </form>

                            <!-- Additional Links -->
                            <div class="text-center">
                                <a class="small" href="forgot-password.html">Forgot Password?</a>
                            </div>
                            <div class="text-center">
                                <a class="small" href="<?php echo base_url('login'); ?>">Already have an account?
                                    Login!</a>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- CAPTCHA Modal -->
            <div id="captchaModal" class="modal fade" tabindex="-1" role="dialog" aria-labelledby="captchaModalLabel"
                aria-hidden="true">
                <div class="modal-dialog modal-dialog-centered" role="document">
                    <div class="modal-content">
                        <div class="modal-header">
                            <h5 class="modal-title" id="captchaModalLabel">Complete CAPTCHA</h5>
                            <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                                <span aria-hidden="true">&times;</span>
                            </button>
                        </div>
                        <div class="modal-body">
                            <div class="slidercaptcha card">
                                <div class="card-body">
                                    <div id="captcha"></div>
                                </div>
                            </div>
                        </div>
                        <div class="modal-footer">
                            <button type="button" id="captchaSubmit" class="btn btn-primary btn-user btn-block"
                                disabled>Verify & Submit</button>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <!-- Scripts -->
        <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/js/longbow.slidercaptcha.min.js"></script>
        <script src="https://cdn.jsdelivr.net/npm/sweetalert2@10"></script>

        <!-- Global helper functions (must be outside document.ready to be accessible across all script blocks) -->
        <script>
            function checkFieldsValidity() {
                var usernameError = $('#usernameError').text();
                var isTermsChecked = $('#termsCheckbox').prop('checked');
                var isPhoneVerified = $('#phoneVerified').val() === '1';
                var isEmailVerified = $('#emailVerified').val() === '1';

                // Enable the button only if there are no errors, phone and email are verified, and the terms checkbox is checked
                if (usernameError === '' && isPhoneVerified && isEmailVerified && isTermsChecked) {
                    $('#registerButton').prop('disabled', false);
                } else {
                    $('#registerButton').prop('disabled', true);
                }
            }
        </script>

        <!-- Custom JavaScript -->
        <script>
            $(document).ready(function () {
                // Initialize Slider CAPTCHA
                var captcha = sliderCaptcha({
                    id: 'captcha',
                    repeatIcon: 'fa fa-redo',
                    onSuccess: function () {
                        $('#captchaSubmit').prop('disabled', false); // Enable submit button after captcha success
                    }
                });

                // Show the CAPTCHA modal on form submission
                $('#registrationForm').on('submit', function (event) {
                    event.preventDefault(); // Prevent default form submission
                    $('#captchaModal').modal('show'); // Show the CAPTCHA modal
                });

                // Handle CAPTCHA verification and form submission
                $('#captchaSubmit').click(function () {
                    if ($('#registrationForm')[0].checkValidity()) {
                        var formData = new FormData($('#registrationForm')[0]);
                        $.ajax({
                            url: '<?php echo base_url(); ?>auth/register_user',
                            type: 'POST',
                            data: formData,
                            processData: false,
                            contentType: false,
                            beforeSend: function () {
                                Swal.fire({
                                    title: 'Registering your account...',
                                    allowOutsideClick: false,
                                    didOpen: () => {
                                        Swal.showLoading()
                                    }
                                });
                            },
                            success: function (response) {
                                Swal.close();

                                // Parse the JSON response
                                var result = JSON.parse(response);

                                if (result.success) {
                                    Swal.fire({
                                        title: 'Registration Successful!',
                                        icon: 'success',
                                        confirmButtonText: 'OK'
                                    }).then(function () {
                                        window.location.href = '<?php echo base_url(); ?>login';
                                    });
                                } else {
                                    Swal.fire({
                                        title: 'Error!',
                                        text: result.error || 'An error occurred.',
                                        icon: 'error',
                                        confirmButtonText: 'Retry'
                                    });
                                }
                            },
                            error: function (xhr, status, error) {
                                Swal.fire({
                                    title: 'Error!',
                                    text: 'An error occurred during registration. Please try again.',
                                    icon: 'error',
                                    confirmButtonText: 'Retry'
                                });
                            }
                        });
                    }
                });

                // Function to check if we should disable the register button
                // (defined globally above — see the checkFieldsValidity script block)

                // Validate username
                $('#exampleUsername').on('keyup', function () {
                    var username = $(this).val();
                    if (username.length < 3) { // Optional: Minimum length before making AJAX call
                        $('#usernameError').text('Username must be at least 3 characters.');
                        checkFieldsValidity();
                        return;
                    }
                    $.ajax({
                        url: '<?php echo base_url(); ?>auth/check_user_exists',
                        type: 'POST',
                        data: { field: 'exampleUsername', value: username },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.status === 'exists') {
                                $('#usernameError').text(result.message); // Display the error message
                            } else {
                                $('#usernameError').text('');
                            }
                            checkFieldsValidity(); // Recheck the validity of fields
                        }
                    });
                });

                // Validate email
                $('#exampleInputEmail').on('keyup', function () {
                    var email = $(this).val();

                    // Don't reset verification if email is already verified and readonly
                    if ($(this).prop('readonly')) {
                        return;
                    }

                    // Reset email verification status when email changes
                    $('#emailVerified').val('0');
                    $('#exampleInputEmail').removeClass('email-verified');
                    $('#emailOtpVerificationGroup').hide();
                    $('#sendEmailOtpBtn').prop('disabled', false).text('Send OTP');

                    // Basic email format validation
                    var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
                    if (!emailPattern.test(email)) {
                        $('#emailError').text('Please enter a valid email address.');
                        $('#sendEmailOtpBtn').prop('disabled', true);
                        checkFieldsValidity();
                        return;
                    }
                    $.ajax({
                        url: '<?php echo base_url(); ?>auth/check_user_exists',
                        type: 'POST',
                        data: { field: 'exampleInputEmail', value: email },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.status === 'exists') {
                                $('#emailError').text(result.message); // Display the error message
                                $('#sendEmailOtpBtn').prop('disabled', true);
                            } else {
                                $('#emailError').text('');
                                // Enable Send OTP button if email is valid and doesn't exist
                                if (emailPattern.test(email)) {
                                    $('#sendEmailOtpBtn').prop('disabled', false);
                                } else {
                                    $('#sendEmailOtpBtn').prop('disabled', true);
                                }
                            }
                            checkFieldsValidity(); // Recheck the validity of fields
                        }
                    });
                });

                // Initialize Phone OTP Handler
                PhoneOTPHandler.init({
                    elements: {
                        phoneField: '#phone',
                        phoneError: '#phoneError',
                        sendOtpBtn: '#sendOtpBtn',
                        otpField: '#phoneOtp',
                        otpError: '#otpError',
                        verifyOtpBtn: '#verifyOtpBtn',
                        otpGroup: '#otpVerificationGroup',
                        phoneVerifiedField: '#phoneVerified'
                    },
                    sendOtpUrl: '<?php echo base_url(); ?>auth/send_phone_otp',
                    verifyOtpUrl: '<?php echo base_url(); ?>auth/verify_phone_otp'
                });

                // Additional phone validation for registration - check if phone exists
                $('#phone').on('input', function() {
                    var phone = $(this).val();

                    // Only check if phone is 10 digits
                    if (phone.length === 10 && /^\d{10}$/.test(phone)) {
                        $.ajax({
                            url: '<?php echo base_url(); ?>auth/check_user_exists',
                            type: 'POST',
                            data: { field: 'phone', value: phone },
                            success: function (response) {
                                var result = JSON.parse(response);
                                if (result.status === 'exists') {
                                    $('#phoneError').text(result.message);
                                    $('#sendOtpBtn').prop('disabled', true);
                                } else {
                                    $('#phoneError').text('');
                                }
                                checkFieldsValidity();
                            }
                        });
                    }
                });

                // Override PhoneOTPHandler success callback to show success message
                var originalVerifyOTP = PhoneOTPHandler.verifyOTP.bind(PhoneOTPHandler);
                PhoneOTPHandler.verifyOTP = function() {
                    var self = this;
                    var phone = $(this.elements.phoneField).val();
                    var otp = $(this.elements.otpField).val();

                    if (otp.length !== this.config.otpLength) {
                        if (this.elements.otpError) {
                            $(this.elements.otpError).text(`Please enter a valid ${this.config.otpLength}-digit OTP.`);
                        }
                        return;
                    }

                    if (this.elements.otpError) {
                        $(this.elements.otpError).text('');
                    }

                    $(this.elements.verifyOtpBtn).prop('disabled', true).text('Verifying...');

                    $.ajax({
                        url: this.config.verifyOtpUrl,
                        type: 'POST',
                        data: { phone: phone, otp: otp },
                        dataType: 'json',
                        success: (response) => {
                            if (response.success) {
                                $(self.elements.phoneVerifiedField).val('1');
                                $(self.elements.phoneField).addClass('is-valid').prop('readonly', true);

                                if (self.elements.otpGroup) {
                                    $(self.elements.otpGroup).hide();
                                }

                                if (self.elements.sendOtpBtn) {
                                    $(self.elements.sendOtpBtn)
                                        .prop('disabled', true)
                                        .text('Verified')
                                        .addClass('btn-success');
                                }

                                // Show success message in phoneError
                                if (self.elements.phoneError) {
                                    $(self.elements.phoneError).html('<span class="text-success"><i class="fas fa-check-circle"></i> Phone number verified successfully!</span>');
                                }

                                // Recheck form validity
                                checkFieldsValidity();

                                // Show SweetAlert
                                if (typeof Swal !== 'undefined') {
                                    Swal.fire({
                                        title: 'Verified!',
                                        text: 'Your phone number has been verified successfully.',
                                        icon: 'success',
                                        timer: 2000,
                                        showConfirmButton: false
                                    });
                                }
                            } else {
                                if (self.elements.otpError) {
                                    $(self.elements.otpError).text(response.error || 'Invalid OTP');
                                }
                                $(self.elements.verifyOtpBtn).prop('disabled', false).text('Verify OTP');
                            }
                        },
                        error: () => {
                            if (self.elements.otpError) {
                                $(self.elements.otpError).text('Network error. Please try again.');
                            }
                            $(self.elements.verifyOtpBtn).prop('disabled', false).text('Verify OTP');
                        }
                    });
                };

                // Toggle submit button based on checkbox state
                $('#termsCheckbox').on('change', function () {
                    checkFieldsValidity(); // Recheck the validity of fields and terms checkbox
                });

                // Email OTP Timer variables
                var emailOtpTimer;
                var emailOtpTimeLeft = 0;

                // Send Email OTP functionality
                $('#sendEmailOtpBtn').on('click', function () {
                    var email = $('#exampleInputEmail').val();
                    var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
                    if (!emailPattern.test(email)) {
                        $('#emailError').text('Please enter a valid email address.');
                        return;
                    }

                    // Show loading state
                    $('#sendEmailOtpSpinner').removeClass('d-none');
                    $('#sendEmailOtpText').text('Sending...');
                    $('#sendEmailOtpBtn').prop('disabled', true);

                    $.ajax({
                        url: '<?php echo base_url(); ?>auth/send_email_otp',
                        type: 'POST',
                        data: {
                            email: email,
                            '<?php echo $this->security->get_csrf_token_name(); ?>': '<?php echo $this->security->get_csrf_hash(); ?>'
                        },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.success) {
                                // Show OTP input field
                                $('#emailOtpVerificationGroup').show();
                                $('#emailError').text('');

                                // Start countdown timer
                                startEmailOtpTimer(60); // 60 seconds

                                Swal.fire({
                                    title: 'OTP Sent!',
                                    text: 'Please check your email for the 6-digit OTP.',
                                    icon: 'success',
                                    timer: 3000,
                                    showConfirmButton: false
                                });
                            } else {
                                $('#emailError').text(result.error || 'Failed to send OTP. Please try again.');
                                Swal.fire({
                                    title: 'Error!',
                                    text: result.error || 'Failed to send OTP. Please try again.',
                                    icon: 'error',
                                    confirmButtonText: 'OK'
                                });
                            }
                        },
                        error: function () {
                            $('#emailError').text('Network error. Please try again.');
                            Swal.fire({
                                title: 'Network Error!',
                                text: 'Please check your connection and try again.',
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        },
                        complete: function () {
                            // Hide loading state
                            $('#sendEmailOtpSpinner').addClass('d-none');
                            $('#sendEmailOtpText').text('Send OTP');
                        }
                    });
                });

                // Verify Email OTP functionality
                $('#verifyEmailOtpBtn').on('click', function () {
                    var email = $('#exampleInputEmail').val();
                    var otp = $('#emailOtp').val();

                    if (otp.length !== 6 || !/^\d{6}$/.test(otp)) {
                        $('#emailOtpError').text('Please enter a valid 6-digit OTP.');
                        return;
                    }

                    // Show loading state
                    $('#verifyEmailOtpSpinner').removeClass('d-none');
                    $('#verifyEmailOtpText').text('Verifying...');
                    $('#verifyEmailOtpBtn').prop('disabled', true);

                    $.ajax({
                        url: '<?php echo base_url(); ?>auth/verify_email_otp',
                        type: 'POST',
                        data: {
                            email: email,
                            otp: otp,
                            '<?php echo $this->security->get_csrf_token_name(); ?>': '<?php echo $this->security->get_csrf_hash(); ?>'
                        },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.success) {
                                // Mark email as verified
                                $('#emailVerified').val('1');
                                $('#exampleInputEmail').addClass('email-verified').prop('readonly', true);
                                $('#sendEmailOtpBtn').prop('disabled', true).text('Verified');
                                $('#emailOtpError').text('');

                                // Hide OTP verification group and show success
                                $('#emailOtpVerificationGroup').hide();
                                $('#emailError').html('<span class="text-success"><i class="fas fa-check-circle"></i> Email address verified successfully!</span>');

                                // Clear timer
                                clearInterval(emailOtpTimer);

                                // Recheck form validity
                                checkFieldsValidity();

                                Swal.fire({
                                    title: 'Verified!',
                                    text: 'Your email address has been verified successfully.',
                                    icon: 'success',
                                    timer: 2000,
                                    showConfirmButton: false
                                });
                            } else {
                                $('#emailOtpError').text(result.error || 'Invalid OTP. Please try again.');
                            }
                        },
                        error: function () {
                            $('#emailOtpError').text('Network error. Please try again.');
                        },
                        complete: function () {
                            // Hide loading state
                            $('#verifyEmailOtpSpinner').addClass('d-none');
                            $('#verifyEmailOtpText').text('Verify');
                            $('#verifyEmailOtpBtn').prop('disabled', false);
                        }
                    });
                });

                // Resend Email OTP functionality
                $('#resendEmailOtpLink').on('click', function (e) {
                    e.preventDefault();
                    if (emailOtpTimeLeft <= 0) {
                        $('#sendEmailOtpBtn').click(); // Trigger send email OTP
                    }
                });

                // Email OTP Timer function
                function startEmailOtpTimer(seconds) {
                    emailOtpTimeLeft = seconds;
                    $('#resendEmailOtpLink').hide();

                    emailOtpTimer = setInterval(function () {
                        emailOtpTimeLeft--;
                        $('#emailOtpTimer').text('(' + emailOtpTimeLeft + 's)');

                        if (emailOtpTimeLeft <= 0) {
                            clearInterval(emailOtpTimer);
                            $('#emailOtpTimer').text('');
                            $('#resendEmailOtpLink').show();
                        }
                    }, 1000);
                }

                // Password Requirements Validation
                $('#exampleInputPassword').on('input', function () {
                    var password = $(this).val();

                    // Define the requirements
                    var requirements = {
                        length: password.length >= 8 && password.length <= 20,
                        uppercase: /[A-Z]/.test(password),
                        digit: /\d/.test(password)
                        // Add more requirements here if needed
                    };

                    // Update the UI based on requirements
                    $.each(requirements, function (key, value) {
                        var element = $('#' + key);
                        if (value) {
                            element.removeClass('text-danger').addClass('text-success');
                            element.find('i').removeClass('fa-times').addClass('fa-check');
                        } else {
                            element.removeClass('text-success').addClass('text-danger');
                            element.find('i').removeClass('fa-check').addClass('fa-times');
                        }
                    });

                    // Integrate with the password strength meter
                    var strength = zxcvbn(password);

                    // Update the progress bar value (0 to 4)
                    $('#passwordStrengthProgress').val(strength.score);

                    // Update strength text
                    var strengthText;
                    switch (strength.score) {
                        case 0:
                            strengthText = 'Very Weak';
                            break;
                        case 1:
                            strengthText = 'Weak';
                            break;
                        case 2:
                            strengthText = 'Fair';
                            break;
                        case 3:
                            strengthText = 'Good';
                            break;
                        case 4:
                            strengthText = 'Strong';
                            break;
                        default:
                            strengthText = '';
                    }

                    // Set strength text
                    $('#passwordStrengthText').text(`Password Strength: ${strengthText}`);

                    // Check if all requirements are met to possibly provide additional feedback
                    var allRequirementsMet = Object.values(requirements).every(function (req) { return req; });
                    if (allRequirementsMet) {
                        $('#passwordError').text(''); // Clear any previous error
                    } else {
                        $('#passwordError').text('Please meet all password requirements.');
                    }

                    // Recheck the validity of fields to enable/disable the register button
                    checkFieldsValidity();
                });

                // Repeat Password Validation
                $('#exampleRepeatPassword').on('input', function () {
                    var password = $('#exampleInputPassword').val();
                    var repeatPassword = $(this).val();

                    if (password !== repeatPassword) {
                        $('#passwordError').text('Passwords do not match.');
                    } else {
                        $('#passwordError').text('');
                    }

                    checkFieldsValidity();
                });
            });

            // Function to toggle password visibility
            function togglePasswordVisibility(passwordFieldId, toggleElement) {
                var passwordField = document.getElementById(passwordFieldId);
                var eyeIcon = toggleElement.querySelector("i");

                if (passwordField.type === "password") {
                    passwordField.type = "text";
                    eyeIcon.classList.remove("fa-eye");
                    eyeIcon.classList.add("fa-eye-slash");
                } else {
                    passwordField.type = "password";
                    eyeIcon.classList.remove("fa-eye-slash");
                    eyeIcon.classList.add("fa-eye");
                }
            }
        </script>

        <!-- Separate Script for Password Strength Meter (Optional) -->
        <script>
            $(document).ready(function () {
                // Password strength meter
                var passwordInput = document.getElementById('exampleInputPassword');
                var passwordStrengthProgress = document.getElementById('passwordStrengthProgress');
                var passwordStrengthText = document.getElementById('passwordStrengthText');

                // Function to update the password strength meter
                passwordInput.addEventListener('input', function () {
                    var password = passwordInput.value;
                    var strength = zxcvbn(password);

                    // Update the progress bar and text based on password strength
                    passwordStrengthProgress.value = strength.score; // Update progress bar value (0 to 4)

                    var strengthText;
                    switch (strength.score) {
                        case 0:
                            strengthText = 'Very Weak';
                            break;
                        case 1:
                            strengthText = 'Weak';
                            break;
                        case 2:
                            strengthText = 'Fair';
                            break;
                        case 3:
                            strengthText = 'Good';
                            break;
                        case 4:
                            strengthText = 'Strong';
                            break;
                        default:
                            strengthText = '';
                    }

                    // Set strength text
                    passwordStrengthText.textContent = `Password Strength: ${strengthText}`;
                });
            });
        </script>


        <!-- Separate Script for Username Generation and Validation -->
        <script>
            function generateUsername(firstName, lastName) {
                // Remove spaces and convert to lowercase
                let baseUsername = (firstName.trim() + lastName.trim()).toLowerCase();
                // Generate a random 3-digit number
                let randomNum = Math.floor(100 + Math.random() * 900);
                return baseUsername + randomNum;
            }


            $(document).ready(function () {
                function checkAndGenerateUsername(firstName, lastName) {
                    let username = generateUsername(firstName, lastName);
                    $('#exampleUsername').val(username);

                    $.ajax({
                        url: '<?php echo base_url(); ?>auth/check_user_exists',
                        type: 'POST',
                        data: { field: 'exampleUsername', value: username },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.status === 'exists') {
                                // If username exists, generate a new one
                                checkAndGenerateUsername(firstName, lastName);
                            } else {
                                $('#usernameError').text('');
                                checkFieldsValidity();
                            }
                        }
                    });
                }

                // Trigger username generation when first name or last name changes
                $('#exampleFirstName, #exampleLastName').on('keyup', function () {
                    var firstName = $('#exampleFirstName').val();
                    var lastName = $('#exampleLastName').val();

                    if (firstName.length > 0 && lastName.length > 0) {
                        checkAndGenerateUsername(firstName, lastName);
                    }
                });

                // Modify the existing username validation
                $('#exampleUsername').on('keyup', function () {
                    var username = $(this).val();
                    if (username.length < 3) {
                        $('#usernameError').text('Username must be at least 3 characters.');
                        checkFieldsValidity();
                        return;
                    }
                    $.ajax({
                        url: '<?php echo base_url(); ?>auth/check_user_exists',
                        type: 'POST',
                        data: { field: 'exampleUsername', value: username },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.status === 'exists') {
                                $('#usernameError').text(result.message);
                            } else {
                                $('#usernameError').text('');
                            }
                            checkFieldsValidity();
                        }
                    });
                });
            });
        </script>
</body>

</html>