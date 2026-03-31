<!DOCTYPE html>
<html lang="en">

<head>

    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="">
    <meta name="author" content="">

    <title><?php echo $title; ?></title>

    <?php $this->load->view('headtop'); ?>

    <!-- Custom fonts for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- Custom styles for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <script src="https://challenges.cloudflare.com/turnstile/v0/api.js"></script>

    <style>
        /* Styles to make the input and eye icon appear similar to your image */
        .password-wrapper {
            position: relative;
            width: 100%;
        }

        .password-wrapper input {
            width: 100%;
            padding-right: 2.5rem;
            /* Add padding to avoid overlap with icon */
        }

        .password-wrapper .toggle-password {
            position: absolute;
            top: 50%;
            right: 1rem;
            /* Position the icon a bit inside the input field */
            transform: translateY(-50%);
            cursor: pointer;
            color: #a0a0a0;
            /* Light gray color for the icon */
        }

        /* Cloudflare Turnstile Responsive Styles */
        .cf-turnstile {
            display: flex;
            justify-content: center;
            align-items: center;
            margin: 20px auto;
            max-width: 100%;
            width: 100%;
        }

        /* Responsive scaling for Cloudflare Turnstile */
        @media (max-width: 576px) {
            .cf-turnstile {
                transform: scale(0.9);
                transform-origin: center;
                margin: 15px auto;
            }
        }

        @media (max-width: 400px) {
            .cf-turnstile {
                transform: scale(0.85);
                transform-origin: center;
                margin: 10px auto;
            }
        }

        @media (max-width: 350px) {
            .cf-turnstile {
                transform: scale(0.75);
                transform-origin: center;
                margin: 10px auto;
            }
        }

        /* Ensure the iframe inside Cloudflare Turnstile is responsive */
        .cf-turnstile iframe {
            max-width: 100%;
        }
    </style>

</head>

<body class="bg-gradient-primary">

    <div class="container">

        <!-- Outer Row -->
        <div class="row justify-content-center">

            <div class="col-xl-10 col-lg-12 col-md-9">

                <div class="card o-hidden border-0 shadow-lg my-5">
                    <div class="card-body p-0">
                        <!-- Nested Row within Card Body -->
                        <div class="row">
                            <div class="col-lg-6 d-none d-lg-block">
                                <img src="<?php echo base_url(); ?>assets/admin/img/login.png" alt="Login Image"
                                    class="img-fluid mt-5">
                            </div>
                            <div class="col-lg-6">
                                <div class="p-5">
                                    <div class="text-center">
                                        <h1 class="h4 text-gray-900 mb-4">Welcome Back!</h1>
                                    </div>

                                    <!-- Display flash messages for errors -->
                                    <?php if ($this->session->flashdata('error')) { ?>
                                        <div class="alert alert-danger">
                                            <?php echo $this->session->flashdata('error'); ?>
                                        </div>
                                    <?php } ?>

                                    <form class="user" method="post" id="loginForm"
                                        action="<?php echo base_url('login/login_process'); ?>">
                                        <div class="form-group">
                                            <input type="email" name="email" class="form-control form-control-user"
                                                id="exampleInputEmail" aria-describedby="emailHelp"
                                                placeholder="Enter Email Address..." required>
                                        </div>

                                        <div class="form-group password-wrapper">
                                            <input type="password" name="password"
                                                class="form-control form-control-user" id="password"
                                                placeholder="Password" required>
                                            <span class="toggle-password" onclick="togglePasswordVisibility()">
                                                <i class="fas fa-eye" id="togglePasswordIcon"></i>
                                            </span>
                                        </div>

                                        <div class="form-group">
                                            <div class="custom-control custom-checkbox small">
                                                <input type="checkbox" class="custom-control-input" id="customCheck" name="remember_me" value="1">
                                                <label class="custom-control-label" for="customCheck">Remember
                                                    Me</label>
                                            </div>
                                        </div>

                                        <!-- Cloudflare Turnstile Widget -->
                                        <div class="form-group">
                                            <div class="cf-turnstile"
                                                 data-sitekey="<?php echo isset($turnstile_site_key) ? $turnstile_site_key : 'YOUR_SITE_KEY_HERE'; ?>"
                                                 data-callback="onTurnstileSuccess"
                                                 data-error-callback="onTurnstileError"
                                                 data-expired-callback="onTurnstileExpired"
                                                 data-theme="<?php echo isset($turnstile_theme) ? $turnstile_theme : 'light'; ?>"
                                                 data-size="<?php echo isset($turnstile_size) ? $turnstile_size : 'normal'; ?>">
                                            </div>
                                            <?php if (isset($turnstile_testing) && $turnstile_testing): ?>
                                                <small class="text-muted">
                                                    <i class="fas fa-flask"></i> Testing Mode Active
                                                </small>
                                            <?php endif; ?>
                                        </div>
                                        <button type="submit" class="btn btn-primary btn-user btn-block">
                                            Login
                                        </button>
                                        <hr>
                                        <!-- <a href="#" class="btn btn-google btn-user btn-block">
                                            <i class="fab fa-google fa-fw"></i> Login with Google
                                        </a> -->
                                        <a href="<?= base_url('googlelogin'); ?>"
                                            class="btn btn-google btn-user btn-block">
                                            <i class="fab fa-google fa-fw"></i> Login with Google
                                        </a>


                                    </form>
                                    <hr>
                                    <div class="text-center">
                                        <a class="small" href="<?php echo base_url('forgotpassword'); ?>">Forgot
                                            Password?</a>
                                    </div>
                                    <div class="text-center">
                                        <a class="small" href="<?php echo base_url('register'); ?>">Create an
                                            Account!</a>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

            </div>

        </div>

    </div>

    <!-- 2FA Modal -->
    <div class="modal fade" id="twoFactorModal" tabindex="-1" role="dialog" aria-labelledby="twoFactorModalLabel"
        aria-hidden="true">
        <div class="modal-dialog modal-dialog-centered" role="document">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title" id="twoFactorModalLabel">
                        <i class="fas fa-shield-alt text-primary mr-2"></i>
                        Two-Factor Authentication
                    </h5>
                </div>
                <div class="modal-body">
                    <div class="text-center mb-4">
                        <i class="fas fa-mobile-alt fa-3x text-primary mb-3"></i>
                        <p class="mb-0">Please enter the 6-digit code from your Google Authenticator app.</p>
                    </div>

                    <div id="twoFactorAlert"></div>

                    <form id="twoFactorForm">
                        <div class="form-group">
                            <input type="text" class="form-control form-control-lg text-center" id="twoFactorCode"
                                name="code" placeholder="000000" maxlength="6" pattern="[0-9]{6}" autocomplete="off"
                                style="font-size: 1.5rem; letter-spacing: 0.5rem;">
                        </div>

                        <button type="submit" class="btn btn-primary btn-block" id="verify2FABtn">
                            <i class="fas fa-check mr-2"></i>Verify Code
                        </button>
                    </form>

                    <div class="text-center mt-3">
                        <small class="text-muted">
                            <i class="fas fa-info-circle mr-1"></i>
                            Code expires in 30 seconds
                        </small>
                    </div>
                </div>
                <div class="modal-footer">
                    <button type="button" class="btn btn-secondary" onclick="cancelTwoFactor()">
                        <i class="fas fa-times mr-2"></i>Cancel
                    </button>
                </div>
            </div>
        </div>
    </div>

    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>

    <script>
        // Turnstile callback functions
        let turnstileToken = null;

        function onTurnstileSuccess(token) {
            turnstileToken = token;
            console.log('Turnstile verification successful');
        }

        function onTurnstileError(error) {
            turnstileToken = null;
            console.error('Turnstile error:', error);
            showAlert('danger', 'Security verification failed. Please refresh the page and try again.');
        }

        function onTurnstileExpired() {
            turnstileToken = null;
            console.log('Turnstile token expired');
            showAlert('warning', 'Security verification expired. Please complete the verification again.');
        }

        function togglePasswordVisibility() {
            const passwordField = document.getElementById("password");
            const toggleIcon = document.getElementById("togglePasswordIcon");
            if (passwordField.type === "password") {
                passwordField.type = "text";
                toggleIcon.classList.remove("fa-eye");
                toggleIcon.classList.add("fa-eye-slash");
            } else {
                passwordField.type = "password";
                toggleIcon.classList.remove("fa-eye-slash");
                toggleIcon.classList.add("fa-eye");
            }
        }

        // Handle login form submission
        $(document).ready(function () {
            $('#loginForm').on('submit', function (e) {
                e.preventDefault();

                // Check if Turnstile token is available
                if (!turnstileToken) {
                    showAlert('warning', 'Please complete the security verification before logging in.');
                    return;
                }

                const submitBtn = $(this).find('button[type="submit"]');
                const originalText = submitBtn.html();

                // Show loading state
                submitBtn.html('<i class="fas fa-spinner fa-spin mr-2"></i>Logging in...').prop('disabled', true);

                // Prepare form data with Turnstile token
                const formData = $(this).serialize() + '&cf-turnstile-response=' + encodeURIComponent(turnstileToken);

                $.ajax({
                    url: '<?php echo base_url('login/login_process'); ?>',
                    type: 'POST',
                    data: formData,
                    dataType: 'json',
                    success: function (response) {
                        if (response.status === 'require_2fa') {
                            // Show 2FA modal
                            $('#twoFactorModal').modal({
                                backdrop: 'static',
                                keyboard: false
                            });
                            $('#twoFactorCode').focus();
                        } else if (response.status === 'success') {
                            // Redirect to dashboard
                            window.location.href = response.redirect;
                        } else {
                            // Show error message
                            showAlert('danger', response.message || 'Login failed. Please try again.');
                        }
                    },
                    error: function () {
                        showAlert('danger', 'An error occurred. Please try again.');
                    },
                    complete: function () {
                        // Reset button state
                        submitBtn.html(originalText).prop('disabled', false);
                    }
                });
            });

            // Handle 2FA form submission
            $('#twoFactorForm').on('submit', function (e) {
                e.preventDefault();

                const code = $('#twoFactorCode').val().trim();
                const rememberMe = $('#customCheck').is(':checked') ? '1' : '0';

                if (code.length !== 6 || !/^\d{6}$/.test(code)) {
                    showTwoFactorAlert('danger', 'Please enter a valid 6-digit code.');
                    return;
                }

                const submitBtn = $('#verify2FABtn');
                const originalText = submitBtn.html();

                // Show loading state
                submitBtn.html('<i class="fas fa-spinner fa-spin mr-2"></i>Verifying...').prop('disabled', true);

                $.ajax({
                    url: '<?php echo base_url('login/verify_2fa'); ?>',
                    type: 'POST',
                    data: {
                        code: code,
                        remember_me: rememberMe
                    },
                    dataType: 'json',
                    success: function (response) {
                        if (response.status === 'success') {
                            // Redirect to dashboard
                            window.location.href = response.redirect;
                        } else {
                            // Show error message
                            showTwoFactorAlert('danger', response.message);
                            $('#twoFactorCode').val('').focus();
                        }
                    },
                    error: function () {
                        showTwoFactorAlert('danger', 'An error occurred. Please try again.');
                        $('#twoFactorCode').val('').focus();
                    },
                    complete: function () {
                        // Reset button state
                        submitBtn.html(originalText).prop('disabled', false);
                    }
                });
            });

            // Auto-format 2FA code input (numbers only)
            $('#twoFactorCode').on('input', function () {
                this.value = this.value.replace(/[^0-9]/g, '');
            });
        });

        function showAlert(type, message) {
            const alertHtml = `
                <div class="alert alert-${type} alert-dismissible fade show" role="alert">
                    ${message}
                    <button type="button" class="close" data-dismiss="alert" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
            `;
            $('.alert').remove();
            $('#loginForm').before(alertHtml);
        }

        function showTwoFactorAlert(type, message) {
            const alertHtml = `
                <div class="alert alert-${type} alert-dismissible fade show" role="alert">
                    ${message}
                    <button type="button" class="close" data-dismiss="alert" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
            `;
            $('#twoFactorAlert').html(alertHtml);
        }

        function cancelTwoFactor() {
            $('#twoFactorModal').modal('hide');
            $('#twoFactorCode').val('');
            $('#twoFactorAlert').empty();

            // Clear any temporary session data
            $.post('<?php echo base_url('login/cancel_2fa'); ?>');
        }
    </script>

</body>

</html>