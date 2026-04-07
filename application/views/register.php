<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo $title; ?></title>

    <!-- daisyUI -->
    <link href="https://cdn.jsdelivr.net/npm/daisyui@4.12.10/dist/full.min.css" rel="stylesheet">
    <!-- Tailwind -->
    <script src="https://cdn.tailwindcss.com"></script>
    <!-- Font Awesome 6 -->
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css">
    <!-- Bootstrap 4 CSS (modal mechanics) -->
    <link rel="stylesheet" href="<?php echo base_url(); ?>assets/css/bootstrap.min.css">
    <!-- Slider CAPTCHA -->
    <link rel="stylesheet" href="<?php echo base_url(); ?>assets/css/slidercaptcha.min.css">
    <!-- SweetAlert2 -->
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@10/dist/sweetalert2.min.css">
    <!-- zxcvbn -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/zxcvbn/4.4.2/zxcvbn.js"></script>
    <!-- base_url for phone-otp-handler.js -->
    <script>var base_url = "<?php echo base_url(); ?>";</script>
    <!-- Phone OTP Handler -->
    <script src="<?php echo base_url('assets/js/phone-otp-handler.js'); ?>"></script>

    <style>
        body { background-color: #f3f4f6; }
        input:focus { box-shadow: none !important; }
        /* Custom checkbox */
        input[type="checkbox"] {
            -webkit-appearance: none; appearance: none;
            width: 1rem; height: 1rem;
            border: 1.5px solid #d1d5db;
            border-radius: 5px;
            background: #fff;
            cursor: pointer;
            transition: all .15s;
            display: inline-grid;
            place-content: center;
            flex-shrink: 0;
        }
        input[type="checkbox"]:checked {
            background-color: #ea580c;
            border-color: #ea580c;
        }
        input[type="checkbox"]:checked::before {
            content: "";
            width: .5rem; height: .5rem;
            background: #fff;
            clip-path: polygon(14% 44%, 0 65%, 50% 100%, 100% 16%, 80% 0%, 43% 62%);
        }
        input[type="checkbox"]:focus { outline: 2px solid #fb923c; outline-offset: 1px; }
        /* password strength progress */
        #passwordStrengthProgress { appearance: none; height: 6px; border-radius: 99px; border: none; }
        #passwordStrengthProgress::-webkit-progress-bar  { background: #e5e7eb; border-radius: 99px; }
        #passwordStrengthProgress::-webkit-progress-value{ border-radius: 99px; transition: all .3s; }
        #passwordStrengthProgress[value="0"]::-webkit-progress-value,
        #passwordStrengthProgress[value="1"]::-webkit-progress-value { background: #ef4444; }
        #passwordStrengthProgress[value="2"]::-webkit-progress-value { background: #f59e0b; }
        #passwordStrengthProgress[value="3"]::-webkit-progress-value { background: #3b82f6; }
        #passwordStrengthProgress[value="4"]::-webkit-progress-value { background: #22c55e; }
        /* OTP group animation */
        #otpVerificationGroup, #emailOtpVerificationGroup { animation: slideDown .3s ease; }
        @keyframes slideDown { from { opacity: 0; transform: translateY(-8px); } to { opacity: 1; transform: translateY(0); } }
        /* file input */
        input[type=file]::file-selector-button {
            margin-right: 12px; border: none; background: #f97316;
            padding: 8px 16px; border-radius: 8px; color: #fff; cursor: pointer; transition: background .2s;
        }
        input[type=file]::file-selector-button:hover { background: #ea580c; }
    </style>
</head>

<body class="min-h-screen py-8 px-4 flex items-start justify-center">

    <div class="w-full max-w-[480px]">

        <!-- Brand -->
        <div class="text-center mb-7">
            <img src="<?php echo base_url(); ?>assets/images/log.svg"
                 alt="Arknox"
                 class="h-12 mx-auto mb-3"
                 onerror="this.style.display='none'">
            <h1 class="text-2xl font-bold text-gray-900 tracking-tight">Arknox</h1>
            <p class="text-gray-500 text-sm mt-0.5">Everything You Need To Create A Website</p>
        </div>

        <!-- Card -->
        <div class="bg-white rounded-2xl border border-gray-200 shadow-sm px-8 py-8">

            <h2 class="text-lg font-semibold text-gray-900 mb-0.5">Create an account</h2>
            <p class="text-gray-400 text-sm mb-6">Fill in the details below to get started.</p>

            <form action="<?php echo base_url('auth/register_user'); ?>" method="post"
                  id="registrationForm" enctype="multipart/form-data" class="space-y-4">

                <!-- CSRF -->
                <input type="hidden" name="<?php echo $this->security->get_csrf_token_name(); ?>"
                       value="<?php echo $this->security->get_csrf_hash(); ?>">

                <!-- First / Last Name -->
                <div class="grid grid-cols-2 gap-3">
                    <div>
                        <p class="text-sm font-medium text-gray-700 mb-1.5">First Name</p>
                        <div class="relative">
                            <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-user"></i></span>
                            <input type="text" id="exampleFirstName" name="exampleFirstName"
                                   class="w-full pl-8 pr-3 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                          focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                                   placeholder="John" required>
                        </div>
                    </div>
                    <div>
                        <p class="text-sm font-medium text-gray-700 mb-1.5">Last Name</p>
                        <div class="relative">
                            <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-user"></i></span>
                            <input type="text" id="exampleLastName" name="exampleLastName"
                                   class="w-full pl-8 pr-3 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                          focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                                   placeholder="Doe" required>
                        </div>
                    </div>
                </div>

                <!-- Username (hidden auto-generated) -->
                <input type="text" id="exampleUsername" name="exampleUsername" placeholder="Username" readonly required hidden>
                <span id="usernameError" class="text-red-500 text-xs hidden"></span>

                <!-- Email + Send OTP -->
                <div>
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Email Address</p>
                    <div class="flex gap-2">
                        <div class="relative flex-1">
                            <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-envelope"></i></span>
                            <input type="email" id="exampleInputEmail" name="exampleInputEmail"
                                   class="w-full pl-8 pr-4 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                          focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                                   placeholder="you@example.com" maxlength="50" required>
                        </div>
                        <button type="button" id="sendEmailOtpBtn"
                                class="px-4 py-2.5 bg-orange-600 hover:bg-orange-700 text-white text-xs font-semibold
                                       rounded-lg transition-colors shrink-0 border-none whitespace-nowrap
                                       disabled:opacity-50 disabled:cursor-not-allowed"
                                disabled>
                            <span id="sendEmailOtpSpinner" class="loading loading-spinner loading-xs hidden"></span>
                            <span id="sendEmailOtpText">Send OTP</span>
                        </button>
                    </div>
                    <span id="emailError" class="text-xs mt-1 text-red-500 block"></span>
                </div>

                <!-- Email OTP Verification -->
                <div id="emailOtpVerificationGroup" style="display:none;">
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Email OTP</p>
                    <div class="flex gap-2">
                        <div class="relative flex-1">
                            <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-key"></i></span>
                            <input type="text" id="emailOtp" name="emailOtp"
                                   class="w-full pl-8 pr-4 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                          tracking-widest font-mono focus:outline-none focus:border-green-500
                                          focus:ring-1 focus:ring-green-400 transition-colors"
                                   placeholder="000000" maxlength="6" pattern="[0-9]{6}">
                        </div>
                        <button type="button" id="verifyEmailOtpBtn"
                                class="px-4 py-2.5 bg-green-600 hover:bg-green-700 text-white text-xs font-semibold
                                       rounded-lg transition-colors shrink-0 border-none whitespace-nowrap">
                            <span id="verifyEmailOtpSpinner" class="loading loading-spinner loading-xs hidden"></span>
                            <span id="verifyEmailOtpText">Verify</span>
                        </button>
                    </div>
                    <span id="emailOtpError" class="text-xs mt-1 text-red-500 block"></span>
                    <p class="text-xs text-gray-400 mt-1">
                        Didn't receive it? <a href="#" id="resendEmailOtpLink" class="text-orange-600 !no-underline hover:underline">Resend OTP</a>
                        <span id="emailOtpTimer" class="text-blue-500 font-medium"></span>
                    </p>
                </div>

                <input type="hidden" id="emailVerified" name="emailVerified" value="0">

                <!-- Phone + Send OTP -->
                <div>
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Mobile Number</p>
                    <div class="flex gap-2">
                        <div class="flex flex-1 border border-gray-300 rounded-lg overflow-hidden
                                    focus-within:border-orange-500 focus-within:ring-1 focus-within:ring-orange-400 transition-colors">
                            <span class="px-3 flex items-center bg-gray-50 text-sm font-semibold text-gray-600 border-r border-gray-300 shrink-0">+91</span>
                            <input type="tel" id="phone" name="phone"
                                   class="flex-1 px-4 py-2.5 text-sm bg-white outline-none border-none"
                                   placeholder="10-digit number" maxlength="10" pattern="[0-9]{10}" required>
                        </div>
                        <button type="button" id="sendOtpBtn"
                                class="px-4 py-2.5 bg-orange-600 hover:bg-orange-700 text-white text-xs font-semibold
                                       rounded-lg transition-colors shrink-0 border-none whitespace-nowrap
                                       disabled:opacity-50 disabled:cursor-not-allowed"
                                disabled>
                            <span id="sendOtpSpinner" class="loading loading-spinner loading-xs hidden"></span>
                            <span id="sendOtpText">Send OTP</span>
                        </button>
                    </div>
                    <span id="phoneError" class="text-xs mt-1 text-red-500 block"></span>
                </div>

                <!-- Phone OTP Verification -->
                <div id="otpVerificationGroup" style="display:none;">
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Phone OTP</p>
                    <div class="flex gap-2">
                        <div class="relative flex-1">
                            <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-key"></i></span>
                            <input type="text" id="phoneOtp" name="phoneOtp"
                                   class="w-full pl-8 pr-4 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                          tracking-widest font-mono focus:outline-none focus:border-green-500
                                          focus:ring-1 focus:ring-green-400 transition-colors"
                                   placeholder="000000" maxlength="6" pattern="[0-9]{6}">
                        </div>
                        <button type="button" id="verifyOtpBtn"
                                class="px-4 py-2.5 bg-green-600 hover:bg-green-700 text-white text-xs font-semibold
                                       rounded-lg transition-colors shrink-0 border-none whitespace-nowrap">
                            <span id="verifyOtpSpinner" class="loading loading-spinner loading-xs hidden"></span>
                            <span id="verifyOtpText">Verify</span>
                        </button>
                    </div>
                    <span id="otpError" class="text-xs mt-1 text-red-500 block"></span>
                    <p class="text-xs text-gray-400 mt-1">
                        Didn't receive it? <a href="#" id="resendOtpLink" class="text-orange-600 !no-underline hover:underline">Resend OTP</a>
                        <span id="otpTimer" class="text-blue-500 font-medium"></span>
                    </p>
                </div>

                <input type="hidden" id="phoneVerified" name="phoneVerified" value="0">

                <!-- Password -->
                <div>
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Password</p>
                    <div class="relative">
                        <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-lock"></i></span>
                        <input type="password" id="exampleInputPassword" name="exampleInputPassword"
                               class="w-full pl-8 pr-10 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                      focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                               placeholder="••••••••" required>
                        <span class="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-gray-600 cursor-pointer"
                              onclick="togglePasswordVisibility('exampleInputPassword', this)">
                            <i class="fas fa-eye text-sm"></i>
                        </span>
                    </div>
                    <small id="passwordError" class="text-red-500 text-xs mt-1 block"></small>
                    <div class="mt-2 space-y-1">
                        <progress id="passwordStrengthProgress" value="0" max="4" class="w-full"></progress>
                        <small id="passwordStrengthText" class="text-gray-400 text-xs"></small>
                    </div>
                    <ul id="passwordRequirements" class="mt-2 space-y-1 list-none p-0">
                        <li id="length"    class="text-red-500 text-xs flex items-center gap-1"><i class="fas fa-times w-3"></i> 8–20 characters</li>
                        <li id="uppercase" class="text-red-500 text-xs flex items-center gap-1"><i class="fas fa-times w-3"></i> One uppercase letter</li>
                        <li id="digit"     class="text-red-500 text-xs flex items-center gap-1"><i class="fas fa-times w-3"></i> One digit</li>
                    </ul>
                </div>

                <!-- Confirm Password -->
                <div>
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Confirm Password</p>
                    <div class="relative">
                        <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none"><i class="fas fa-lock"></i></span>
                        <input type="password" id="exampleRepeatPassword" name="exampleRepeatPassword"
                               class="w-full pl-8 pr-10 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                      focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                               placeholder="••••••••" required>
                        <span class="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-gray-600 cursor-pointer"
                              onclick="togglePasswordVisibility('exampleRepeatPassword', this)">
                            <i class="fas fa-eye text-sm"></i>
                        </span>
                    </div>
                </div>

                <!-- Terms -->
                <div class="flex items-start gap-2 pt-1">
                    <input type="checkbox" id="termsCheckbox" class="mt-0.5" required>
                    <label for="termsCheckbox" class="text-sm text-gray-500 cursor-pointer leading-snug">
                        I agree to the
                        <a href="<?php echo base_url(); ?>terms"
                           class="text-orange-600 !no-underline hover:underline">Terms and Conditions</a>
                    </label>
                </div>

                <!-- Register button -->
                <button type="submit" id="registerButton"
                        class="w-full py-2.5 px-4 bg-orange-600 hover:bg-orange-700 text-white font-semibold
                               text-sm rounded-lg transition-colors border-0 shadow-sm"
                        disabled>
                    Create Account
                </button>

                <!-- Divider -->
                <div class="flex items-center gap-3">
                    <div class="flex-1 h-px bg-gray-200"></div>
                    <span class="text-xs text-gray-400">or</span>
                    <div class="flex-1 h-px bg-gray-200"></div>
                </div>

                <!-- Google -->
                <a href="<?php echo base_url('googlelogin'); ?>"
                   class="flex items-center justify-center gap-2.5 w-full py-2.5 px-4 rounded-lg
                          border border-gray-300 hover:border-gray-400 hover:bg-gray-50
                          text-sm font-medium text-gray-700 !no-underline transition-colors duration-150">
                    <svg class="w-4 h-4 shrink-0" viewBox="0 0 24 24">
                        <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                        <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                        <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"/>
                        <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"/>
                    </svg>
                    Continue with Google
                </a>

            </form>

        </div>

        <!-- Footer -->
        <p class="text-center text-sm text-gray-500 mt-5">
            Already have an account?
            <a href="<?php echo base_url('login'); ?>"
               class="text-orange-600 hover:text-orange-700 font-semibold !no-underline">
                Sign in
            </a>
        </p>

    </div>

    <!-- ══ Slider CAPTCHA Modal ══ -->
    <div id="captchaModal" class="modal fade" tabindex="-1" role="dialog" aria-hidden="true">
        <div class="modal-dialog modal-dialog-centered" role="document">
            <div class="modal-content rounded-2xl border-0 shadow-2xl overflow-hidden">

                <div class="flex items-center justify-between px-6 py-4 bg-gradient-to-r from-orange-500 to-orange-600">
                    <div class="flex items-center gap-3">
                        <div class="w-8 h-8 rounded-xl bg-white/20 flex items-center justify-center">
                            <i class="fas fa-robot text-white text-sm"></i>
                        </div>
                        <h5 class="font-bold text-white text-sm m-0">Security Verification</h5>
                    </div>
                    <button type="button" class="bg-transparent border-0 text-white/70 hover:text-white"
                            data-dismiss="modal">
                        <i class="fas fa-times"></i>
                    </button>
                </div>

                <div class="px-6 py-6">
                    <p class="text-sm text-gray-500 mb-4 text-center">
                        Complete the slider puzzle to verify you're human.
                    </p>
                    <div class="slidercaptcha card border-0 shadow-none">
                        <div class="card-body p-0">
                            <div id="captcha"></div>
                        </div>
                    </div>
                </div>

                <div class="px-6 pb-6">
                    <button type="button" id="captchaSubmit"
                            class="w-full py-2.5 px-4 bg-orange-600 hover:bg-orange-700 text-white font-semibold
                                   text-sm rounded-lg transition-colors border-0"
                            disabled>
                        <i class="fas fa-check mr-1"></i> Verify &amp; Submit
                    </button>
                </div>

            </div>
        </div>
    </div>

    <!-- Scripts -->
    <script src="https://code.jquery.com/jquery-3.6.0.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/bootstrap@4.6.2/dist/js/bootstrap.bundle.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/js/longbow.slidercaptcha.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@10"></script>

    <script>
        // ── helpers ──────────────────────────────────────────────
        function checkFieldsValidity() {
            var usernameError   = $('#usernameError').text();
            var isTermsChecked  = $('#termsCheckbox').prop('checked');
            var isPhoneVerified = $('#phoneVerified').val() === '1';
            var isEmailVerified = $('#emailVerified').val() === '1';

            if (usernameError === '' && isPhoneVerified && isEmailVerified && isTermsChecked) {
                $('#registerButton').prop('disabled', false);
            } else {
                $('#registerButton').prop('disabled', true);
            }
        }

        function showSpinner(id)  { $('#' + id).removeClass('hidden'); }
        function hideSpinner(id)  { $('#' + id).addClass('hidden'); }

        $(document).ready(function () {

            // ── Slider CAPTCHA ───────────────────────────────────
            var captcha = sliderCaptcha({
                id: 'captcha',
                repeatIcon: 'fa fa-redo',
                onSuccess: function () { $('#captchaSubmit').prop('disabled', false); }
            });

            $('#registrationForm').on('submit', function (e) {
                e.preventDefault();
                $('#captchaModal').modal('show');
            });

            $('#captchaSubmit').click(function () {
                if ($('#registrationForm')[0].checkValidity()) {
                    var formData = new FormData($('#registrationForm')[0]);
                    $.ajax({
                        url: base_url + 'auth/register_user',
                        type: 'POST',
                        data: formData,
                        processData: false,
                        contentType: false,
                        beforeSend: function () {
                            Swal.fire({ title: 'Registering your account…', allowOutsideClick: false,
                                        didOpen: () => Swal.showLoading() });
                        },
                        success: function (response) {
                            Swal.close();
                            var result = JSON.parse(response);
                            if (result.success) {
                                Swal.fire({ title: 'Registration Successful!', icon: 'success',
                                            confirmButtonText: 'OK' })
                                    .then(function () { window.location.href = base_url + 'login'; });
                            } else {
                                Swal.fire({ title: 'Error!', text: result.error || 'An error occurred.',
                                            icon: 'error', confirmButtonText: 'Retry' });
                            }
                        },
                        error: function () {
                            Swal.fire({ title: 'Error!',
                                        text: 'An error occurred during registration. Please try again.',
                                        icon: 'error', confirmButtonText: 'Retry' });
                        }
                    });
                }
            });

            // ── Username validation ──────────────────────────────
            $('#exampleUsername').on('keyup', function () {
                var username = $(this).val();
                if (username.length < 3) {
                    $('#usernameError').text('Username must be at least 3 characters.');
                    checkFieldsValidity(); return;
                }
                $.ajax({
                    url: base_url + 'auth/check_user_exists', type: 'POST',
                    data: { field: 'exampleUsername', value: username },
                    success: function (response) {
                        var result = JSON.parse(response);
                        $('#usernameError').text(result.status === 'exists' ? result.message : '');
                        checkFieldsValidity();
                    }
                });
            });

            // ── Email validation ─────────────────────────────────
            $('#exampleInputEmail').on('keyup', function () {
                var email = $(this).val();
                if ($(this).prop('readonly')) return;

                $('#emailVerified').val('0');
                $('#exampleInputEmail').removeClass('email-verified');
                $('#emailOtpVerificationGroup').hide();
                $('#sendEmailOtpBtn').prop('disabled', false).find('#sendEmailOtpText').text('Send OTP');

                var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
                if (!emailPattern.test(email)) {
                    $('#emailError').text('Please enter a valid email address.');
                    $('#sendEmailOtpBtn').prop('disabled', true);
                    checkFieldsValidity(); return;
                }

                $.ajax({
                    url: base_url + 'auth/check_user_exists', type: 'POST',
                    data: { field: 'exampleInputEmail', value: email },
                    success: function (response) {
                        var result = JSON.parse(response);
                        if (result.status === 'exists') {
                            $('#emailError').text(result.message);
                            $('#sendEmailOtpBtn').prop('disabled', true);
                        } else {
                            $('#emailError').text('');
                            $('#sendEmailOtpBtn').prop('disabled', !emailPattern.test(email));
                        }
                        checkFieldsValidity();
                    }
                });
            });

            // ── Phone OTP Handler ────────────────────────────────
            PhoneOTPHandler.init({
                elements: {
                    phoneField: '#phone', phoneError: '#phoneError',
                    sendOtpBtn: '#sendOtpBtn', otpField: '#phoneOtp', otpError: '#otpError',
                    verifyOtpBtn: '#verifyOtpBtn', otpGroup: '#otpVerificationGroup',
                    phoneVerifiedField: '#phoneVerified'
                },
                sendOtpUrl: base_url + 'auth/send_phone_otp',
                verifyOtpUrl: base_url + 'auth/verify_phone_otp'
            });

            // Phone exists check
            $('#phone').on('input', function () {
                var phone = $(this).val();
                if (phone.length === 10 && /^\d{10}$/.test(phone)) {
                    $.ajax({
                        url: base_url + 'auth/check_user_exists', type: 'POST',
                        data: { field: 'phone', value: phone },
                        success: function (response) {
                            var result = JSON.parse(response);
                            if (result.status === 'exists') {
                                $('#phoneError').text(result.message);
                                $('#sendOtpBtn').prop('disabled', true);
                            } else { $('#phoneError').text(''); }
                            checkFieldsValidity();
                        }
                    });
                }
            });

            // Override phone verify callback
            var self = PhoneOTPHandler;
            PhoneOTPHandler.verifyOTP = function () {
                var phone = $(this.elements.phoneField).val();
                var otp   = $(this.elements.otpField).val();

                if (otp.length !== this.config.otpLength) {
                    $(this.elements.otpError).text('Please enter a valid ' + this.config.otpLength + '-digit OTP.');
                    return;
                }
                $(this.elements.otpError).text('');
                $(this.elements.verifyOtpBtn).prop('disabled', true).text('Verifying…');

                $.ajax({
                    url: this.config.verifyOtpUrl, type: 'POST',
                    data: { phone: phone, otp: otp }, dataType: 'json',
                    success: (response) => {
                        if (response.success) {
                            $(self.elements.phoneVerifiedField).val('1');
                            $(self.elements.phoneField).addClass('is-valid').prop('readonly', true);
                            $(self.elements.otpGroup).hide();
                            $(self.elements.sendOtpBtn).prop('disabled', true).text('Verified').addClass('btn-success');
                            $(self.elements.phoneError).html('<span class="text-success text-xs"><i class="fas fa-check-circle mr-1"></i>Phone verified!</span>');
                            checkFieldsValidity();
                            if (typeof Swal !== 'undefined') {
                                Swal.fire({ title: 'Verified!', text: 'Phone number verified.',
                                            icon: 'success', timer: 2000, showConfirmButton: false });
                            }
                        } else {
                            $(self.elements.otpError).text(response.error || 'Invalid OTP');
                            $(self.elements.verifyOtpBtn).prop('disabled', false).text('Verify');
                        }
                    },
                    error: () => {
                        $(self.elements.otpError).text('Network error. Please try again.');
                        $(self.elements.verifyOtpBtn).prop('disabled', false).text('Verify');
                    }
                });
            };

            // ── Terms checkbox ───────────────────────────────────
            $('#termsCheckbox').on('change', checkFieldsValidity);

            // ── Email OTP send ───────────────────────────────────
            var emailOtpTimer, emailOtpTimeLeft = 0;

            $('#sendEmailOtpBtn').on('click', function () {
                var email = $('#exampleInputEmail').val();
                var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
                if (!emailPattern.test(email)) { $('#emailError').text('Please enter a valid email address.'); return; }

                showSpinner('sendEmailOtpSpinner');
                $('#sendEmailOtpText').text('Sending…');
                $('#sendEmailOtpBtn').prop('disabled', true);

                $.ajax({
                    url: base_url + 'auth/send_email_otp', type: 'POST',
                    data: { email: email,
                            '<?php echo $this->security->get_csrf_token_name(); ?>': '<?php echo $this->security->get_csrf_hash(); ?>' },
                    success: function (response) {
                        var result = JSON.parse(response);
                        if (result.success) {
                            $('#emailOtpVerificationGroup').show();
                            $('#emailError').text('');
                            startEmailOtpTimer(60);
                            Swal.fire({ title: 'OTP Sent!', text: 'Check your email for the 6-digit OTP.',
                                        icon: 'success', timer: 3000, showConfirmButton: false });
                        } else {
                            $('#emailError').text(result.error || 'Failed to send OTP.');
                            Swal.fire({ title: 'Error!', text: result.error || 'Failed to send OTP.',
                                        icon: 'error', confirmButtonText: 'OK' });
                        }
                    },
                    error: function () {
                        $('#emailError').text('Network error. Please try again.');
                        Swal.fire({ title: 'Network Error!', text: 'Check your connection and try again.',
                                    icon: 'error', confirmButtonText: 'OK' });
                    },
                    complete: function () {
                        hideSpinner('sendEmailOtpSpinner');
                        $('#sendEmailOtpText').text('Send OTP');
                    }
                });
            });

            // ── Email OTP verify ─────────────────────────────────
            $('#verifyEmailOtpBtn').on('click', function () {
                var email = $('#exampleInputEmail').val();
                var otp   = $('#emailOtp').val();

                if (otp.length !== 6 || !/^\d{6}$/.test(otp)) {
                    $('#emailOtpError').text('Please enter a valid 6-digit OTP.'); return;
                }

                showSpinner('verifyEmailOtpSpinner');
                $('#verifyEmailOtpText').text('Verifying…');
                $('#verifyEmailOtpBtn').prop('disabled', true);

                $.ajax({
                    url: base_url + 'auth/verify_email_otp', type: 'POST',
                    data: { email: email, otp: otp,
                            '<?php echo $this->security->get_csrf_token_name(); ?>': '<?php echo $this->security->get_csrf_hash(); ?>' },
                    success: function (response) {
                        var result = JSON.parse(response);
                        if (result.success) {
                            $('#emailVerified').val('1');
                            $('#exampleInputEmail').addClass('email-verified').prop('readonly', true);
                            $('#sendEmailOtpBtn').prop('disabled', true).find('#sendEmailOtpText').text('Verified');
                            $('#emailOtpError').text('');
                            $('#emailOtpVerificationGroup').hide();
                            $('#emailError').html('<span class="text-success text-xs"><i class="fas fa-check-circle mr-1"></i>Email verified!</span>');
                            clearInterval(emailOtpTimer);
                            checkFieldsValidity();
                            Swal.fire({ title: 'Verified!', text: 'Email verified successfully.',
                                        icon: 'success', timer: 2000, showConfirmButton: false });
                        } else {
                            $('#emailOtpError').text(result.error || 'Invalid OTP. Please try again.');
                        }
                    },
                    error: function () { $('#emailOtpError').text('Network error. Please try again.'); },
                    complete: function () {
                        hideSpinner('verifyEmailOtpSpinner');
                        $('#verifyEmailOtpText').text('Verify');
                        $('#verifyEmailOtpBtn').prop('disabled', false);
                    }
                });
            });

            // Resend email OTP
            $('#resendEmailOtpLink').on('click', function (e) {
                e.preventDefault();
                if (emailOtpTimeLeft <= 0) $('#sendEmailOtpBtn').click();
            });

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

            // ── Password validation ──────────────────────────────
            $('#exampleInputPassword').on('input', function () {
                var password = $(this).val();
                var reqs = {
                    length:    password.length >= 8 && password.length <= 20,
                    uppercase: /[A-Z]/.test(password),
                    digit:     /\d/.test(password)
                };
                $.each(reqs, function (key, ok) {
                    var el = $('#' + key);
                    el.toggleClass('text-error', !ok).toggleClass('text-success', ok);
                    el.find('i').toggleClass('fa-times', !ok).toggleClass('fa-check', ok);
                });

                var strength = zxcvbn(password);
                $('#passwordStrengthProgress').val(strength.score);
                var labels = ['Very Weak', 'Weak', 'Fair', 'Good', 'Strong'];
                $('#passwordStrengthText').text('Strength: ' + (labels[strength.score] || ''));

                var allMet = Object.values(reqs).every(Boolean);
                $('#passwordError').text(allMet ? '' : 'Please meet all password requirements.');
                checkFieldsValidity();
            });

            $('#exampleRepeatPassword').on('input', function () {
                var match = $('#exampleInputPassword').val() === $(this).val();
                $('#passwordError').text(match ? '' : 'Passwords do not match.');
                checkFieldsValidity();
            });
        });

        // ── Password eye toggle ──────────────────────────────────
        function togglePasswordVisibility(fieldId, toggleEl) {
            var field = document.getElementById(fieldId);
            var icon  = toggleEl.querySelector('i');
            if (field.type === 'password') {
                field.type = 'text';
                icon.classList.replace('fa-eye', 'fa-eye-slash');
            } else {
                field.type = 'password';
                icon.classList.replace('fa-eye-slash', 'fa-eye');
            }
        }
    </script>

    <!-- Username auto-generation -->
    <script>
        function generateUsername(firstName, lastName) {
            var base = (firstName.trim() + lastName.trim()).toLowerCase();
            return base + Math.floor(100 + Math.random() * 900);
        }

        $(document).ready(function () {
            function checkAndGenerateUsername(firstName, lastName) {
                var username = generateUsername(firstName, lastName);
                $('#exampleUsername').val(username);
                $.ajax({
                    url: base_url + 'auth/check_user_exists', type: 'POST',
                    data: { field: 'exampleUsername', value: username },
                    success: function (response) {
                        var result = JSON.parse(response);
                        if (result.status === 'exists') {
                            checkAndGenerateUsername(firstName, lastName);
                        } else {
                            $('#usernameError').text('');
                            checkFieldsValidity();
                        }
                    }
                });
            }

            $('#exampleFirstName, #exampleLastName').on('keyup', function () {
                var fn = $('#exampleFirstName').val(), ln = $('#exampleLastName').val();
                if (fn.length > 0 && ln.length > 0) checkAndGenerateUsername(fn, ln);
            });

            $('#exampleUsername').on('keyup', function () {
                var username = $(this).val();
                if (username.length < 3) { $('#usernameError').text('Min 3 characters.'); checkFieldsValidity(); return; }
                $.ajax({
                    url: base_url + 'auth/check_user_exists', type: 'POST',
                    data: { field: 'exampleUsername', value: username },
                    success: function (response) {
                        var result = JSON.parse(response);
                        $('#usernameError').text(result.status === 'exists' ? result.message : '');
                        checkFieldsValidity();
                    }
                });
            });
        });
    </script>

</body>
</html>
