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
        /* Styles to match login page */
        .password-wrapper {
            position: relative;
            width: 100%;
        }

        .password-wrapper input {
            width: 100%;
            padding-right: 2.5rem;
        }

        .password-wrapper .toggle-password {
            position: absolute;
            top: 50%;
            right: 1rem;
            transform: translateY(-50%);
            cursor: pointer;
            color: #a0a0a0;
        }

        .password-requirements {
            font-size: 12px;
            color: #858796;
            margin-top: 10px;
        }

        .requirement {
            margin-bottom: 5px;
        }

        .requirement i {
            margin-right: 5px;
        }

        .requirement.valid {
            color: #1cc88a;
        }

        .requirement.invalid {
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
                                        <h1 class="h4 text-gray-900 mb-2">Reset Your Password</h1>
                                        <p class="mb-4">Enter your new password below.</p>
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

                                    <form class="user" method="post" action="<?php echo base_url('forgotpassword/update_password'); ?>">
                                        <div class="form-group password-wrapper">
                                            <input type="password" name="password" class="form-control form-control-user"
                                                id="password" placeholder="New Password" required>
                                            <span class="toggle-password" onclick="togglePasswordVisibility('password')">
                                                <i class="fas fa-eye" id="togglePasswordIcon"></i>
                                            </span>
                                        </div>

                                        <div class="password-requirements">
                                            <div class="requirement" id="length">
                                                <i class="fas fa-times-circle"></i> At least 8 characters
                                            </div>
                                            <div class="requirement" id="uppercase">
                                                <i class="fas fa-times-circle"></i> At least one uppercase letter
                                            </div>
                                            <div class="requirement" id="number">
                                                <i class="fas fa-times-circle"></i> At least one number
                                            </div>
                                        </div>

                                        <div class="form-group password-wrapper mt-3">
                                            <input type="password" name="confirm_password" class="form-control form-control-user"
                                                id="confirmPassword" placeholder="Confirm Password" required>
                                            <span class="toggle-password" onclick="togglePasswordVisibility('confirmPassword')">
                                                <i class="fas fa-eye" id="toggleConfirmPasswordIcon"></i>
                                            </span>
                                        </div>

                                        <button type="submit" class="btn btn-primary btn-user btn-block">
                                            Reset Password
                                        </button>
                                    </form>
                                    <hr>
                                    <div class="text-center">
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
        // Toggle password visibility
        function togglePasswordVisibility(fieldId) {
            var passwordField = document.getElementById(fieldId);
            var iconId = fieldId === 'password' ? 'togglePasswordIcon' : 'toggleConfirmPasswordIcon';
            var icon = document.getElementById(iconId);

            if (passwordField.type === "password") {
                passwordField.type = "text";
                icon.classList.remove("fa-eye");
                icon.classList.add("fa-eye-slash");
            } else {
                passwordField.type = "password";
                icon.classList.remove("fa-eye-slash");
                icon.classList.add("fa-eye");
            }
        }

        // Password validation
        document.getElementById('password').addEventListener('input', function() {
            var password = this.value;

            // Check length
            var lengthRequirement = document.getElementById('length');
            if (password.length >= 8) {
                lengthRequirement.classList.add('valid');
                lengthRequirement.classList.remove('invalid');
                lengthRequirement.querySelector('i').classList.remove('fa-times-circle');
                lengthRequirement.querySelector('i').classList.add('fa-check-circle');
            } else {
                lengthRequirement.classList.add('invalid');
                lengthRequirement.classList.remove('valid');
                lengthRequirement.querySelector('i').classList.remove('fa-check-circle');
                lengthRequirement.querySelector('i').classList.add('fa-times-circle');
            }

            // Check uppercase
            var uppercaseRequirement = document.getElementById('uppercase');
            if (/[A-Z]/.test(password)) {
                uppercaseRequirement.classList.add('valid');
                uppercaseRequirement.classList.remove('invalid');
                uppercaseRequirement.querySelector('i').classList.remove('fa-times-circle');
                uppercaseRequirement.querySelector('i').classList.add('fa-check-circle');
            } else {
                uppercaseRequirement.classList.add('invalid');
                uppercaseRequirement.classList.remove('valid');
                uppercaseRequirement.querySelector('i').classList.remove('fa-check-circle');
                uppercaseRequirement.querySelector('i').classList.add('fa-times-circle');
            }

            // Check number
            var numberRequirement = document.getElementById('number');
            if (/\d/.test(password)) {
                numberRequirement.classList.add('valid');
                numberRequirement.classList.remove('invalid');
                numberRequirement.querySelector('i').classList.remove('fa-times-circle');
                numberRequirement.querySelector('i').classList.add('fa-check-circle');
            } else {
                numberRequirement.classList.add('invalid');
                numberRequirement.classList.remove('valid');
                numberRequirement.querySelector('i').classList.remove('fa-check-circle');
                numberRequirement.querySelector('i').classList.add('fa-times-circle');
            }
        });

        // Confirm password validation
        document.getElementById('confirmPassword').addEventListener('input', function() {
            var password = document.getElementById('password').value;
            var confirmPassword = this.value;

            if (password === confirmPassword) {
                this.setCustomValidity('');
            } else {
                this.setCustomValidity('Passwords do not match');
            }
        });
    </script>
</body>
</html>
