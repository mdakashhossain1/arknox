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
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- Custom styles for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <style>
        .otp-input {
            letter-spacing: 10px;
            font-size: 24px;
            text-align: center;
            font-weight: bold;
        }
        .resend-link {
            cursor: pointer;
            color: #4e73df;
        }
        .resend-link:hover {
            text-decoration: underline;
        }
        #countdown {
            font-weight: bold;
            color: #e74a3b;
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
                                        <h1 class="h4 text-gray-900 mb-2">Verify OTP</h1>
                                        <p class="mb-4">We've sent a One-Time Password (OTP) to your email address.
                                            Please enter it below to continue.</p>
                                    </div>

                                    <!-- Display flash messages for errors -->
                                    <?php if ($this->session->flashdata('error')): ?>
                                        <div class="alert alert-danger">
                                            <?php echo $this->session->flashdata('error'); ?>
                                        </div>
                                    <?php endif; ?>

                                    <?php if ($this->session->flashdata('success')): ?>
                                        <div class="alert alert-success">
                                            <?php echo $this->session->flashdata('success'); ?>
                                        </div>
                                    <?php endif; ?>

                                    <?php if (validation_errors()): ?>
                                        <div class="alert alert-danger">
                                            <?php echo validation_errors(); ?>
                                        </div>
                                    <?php endif; ?>

                                    <form class="user" method="post" action="<?php echo base_url('forgotpassword/verify_otp'); ?>">
                                        <div class="form-group">
                                            <input type="text" name="otp" class="form-control form-control-user otp-input"
                                                id="otpInput" placeholder="Enter OTP" maxlength="6" required
                                                pattern="[0-9]{6}" title="Please enter a 6-digit OTP">
                                        </div>
                                        <button type="submit" class="btn btn-primary btn-user btn-block">
                                            Verify OTP
                                        </button>
                                    </form>
                                    <hr>
                                    <div class="text-center">
                                        <p>Didn't receive the OTP? <span id="countdown">15:00</span></p>
                                        <a class="small resend-link" id="resendLink" style="display: none;"
                                           href="<?php echo base_url('forgotpassword'); ?>">Resend OTP</a>
                                    </div>
                                    <div class="text-center mt-3">
                                        <a class="small" href="<?php echo base_url('login'); ?>">Back to Login</a>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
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
        // OTP input validation - only allow numbers
        document.getElementById('otpInput').addEventListener('input', function (e) {
            this.value = this.value.replace(/[^0-9]/g, '');
        });

        // Countdown timer for resend OTP
        function startCountdown() {
            var minutes = 15;
            var seconds = 0;
            var countdownElement = document.getElementById('countdown');
            var resendLink = document.getElementById('resendLink');

            var interval = setInterval(function() {
                if (seconds === 0) {
                    if (minutes === 0) {
                        clearInterval(interval);
                        countdownElement.style.display = 'none';
                        resendLink.style.display = 'inline';
                        return;
                    }
                    minutes--;
                    seconds = 59;
                } else {
                    seconds--;
                }

                var displayMinutes = minutes < 10 ? '0' + minutes : minutes;
                var displaySeconds = seconds < 10 ? '0' + seconds : seconds;
                countdownElement.textContent = displayMinutes + ':' + displaySeconds;
            }, 1000);
        }

        // Start countdown when page loads
        window.onload = function() {
            startCountdown();
        };
    </script>
</body>
</html>
