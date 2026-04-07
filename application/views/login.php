<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo $title; ?></title>

    <!-- daisyUI -->
    <link href="https://cdn.jsdelivr.net/npm/daisyui@4.12.10/dist/full.min.css" rel="stylesheet">
    <!-- Tailwind -->
    <script src="https://cdn.tailwindcss.com"></script>
    <!-- Font Awesome 6 -->
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css">
    <!-- Bootstrap 4 CSS (modal mechanics only) -->
    <link rel="stylesheet" href="<?php echo base_url(); ?>assets/css/bootstrap.min.css">
    <!-- Cloudflare Turnstile -->
    <script src="https://challenges.cloudflare.com/turnstile/v0/api.js" async defer></script>

    <style>
        body { background-color: #f3f4f6; }
        .cf-turnstile { display: flex; justify-content: center; margin: 0 auto; }
        @media (max-width: 400px) { .cf-turnstile { transform: scale(.85); transform-origin: center; } }
        @media (max-width: 350px) { .cf-turnstile { transform: scale(.75); transform-origin: center; } }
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
    </style>
</head>

<body class="min-h-screen flex items-center justify-center p-4">

    <div class="w-full max-w-[420px]">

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

            <h2 class="text-lg font-semibold text-gray-900 mb-0.5">Sign in to your account</h2>
            <p class="text-gray-400 text-sm mb-6">Welcome back! Please enter your details.</p>

            <!-- Flash error -->
            <?php if ($this->session->flashdata('error')): ?>
                <div class="flex items-start gap-2 bg-red-50 border border-red-200 text-red-700 text-sm rounded-lg px-3.5 py-3 mb-5">
                    <i class="fas fa-circle-exclamation mt-0.5 shrink-0 text-xs"></i>
                    <span><?php echo $this->session->flashdata('error'); ?></span>
                </div>
            <?php endif; ?>

            <form id="loginForm" method="post" action="<?php echo base_url('login/login_process'); ?>" class="space-y-4">

                <!-- Email -->
                <div>
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Email address</p>
                    <div class="relative">
                        <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none">
                            <i class="fas fa-envelope"></i>
                        </span>
                        <input type="email" name="email" id="exampleInputEmail"
                               class="w-full pl-8 pr-4 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                      focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                               placeholder="you@example.com" required>
                    </div>
                </div>

                <!-- Password -->
                <div>
                    <div class="flex items-center justify-between mb-1.5">
                        <p class="text-sm font-medium text-gray-700 m-0">Password</p>
                        <a href="<?php echo base_url('forgotpassword'); ?>"
                           class="text-xs text-orange-600 hover:text-orange-700 !no-underline font-medium">
                            Forgot password?
                        </a>
                    </div>
                    <div class="relative">
                        <span class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 text-xs pointer-events-none">
                            <i class="fas fa-lock"></i>
                        </span>
                        <input type="password" name="password" id="password"
                               class="w-full pl-8 pr-10 py-2.5 border border-gray-300 rounded-lg text-sm bg-white
                                      focus:outline-none focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                               placeholder="••••••••" required>
                        <button type="button" onclick="togglePasswordVisibility()"
                                class="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-gray-600 transition-colors bg-transparent border-0 p-0">
                            <i class="fas fa-eye text-sm" id="togglePasswordIcon"></i>
                        </button>
                    </div>
                </div>

                <!-- Remember me -->
                <div class="flex items-center gap-2">
                    <input type="checkbox" id="customCheck" name="remember_me" value="1">
                    <label for="customCheck" class="text-sm text-gray-500 cursor-pointer select-none">
                        Remember me for 30 days
                    </label>
                </div>

                <!-- Turnstile -->
                <div class="cf-turnstile"
                     data-sitekey="<?php echo isset($turnstile_site_key) ? $turnstile_site_key : 'YOUR_SITE_KEY_HERE'; ?>"
                     data-callback="onTurnstileSuccess"
                     data-error-callback="onTurnstileError"
                     data-expired-callback="onTurnstileExpired"
                     data-theme="light"
                     data-size="<?php echo isset($turnstile_size) ? $turnstile_size : 'normal'; ?>">
                </div>
                <?php if (isset($turnstile_testing) && $turnstile_testing): ?>
                    <p class="text-xs text-gray-400 text-center -mt-2">
                        <i class="fas fa-flask mr-1"></i> Testing Mode Active
                    </p>
                <?php endif; ?>

                <!-- Submit -->
                <button type="submit"
                        class="w-full py-2.5 px-4 bg-orange-600 hover:bg-orange-700 text-white font-semibold
                               text-sm rounded-lg transition-colors border-0 shadow-sm">
                    Sign in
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
            Don't have an account?
            <a href="<?php echo base_url('register'); ?>"
               class="text-orange-600 hover:text-orange-700 font-semibold !no-underline">
                Sign up for free
            </a>
        </p>

    </div>

    <!-- ══ 2FA Modal (pure JS show/hide, Tailwind + daisyUI styled) ══ -->
    <div id="twoFactorModal"
         class="hidden fixed inset-0 z-[9999] flex items-center justify-center p-4"
         style="background:rgba(0,0,0,0.5);">

        <div class="bg-white rounded-2xl shadow-2xl w-full max-w-sm overflow-hidden">

            <!-- Header -->
            <div class="flex items-center justify-between px-6 py-4 bg-gradient-to-r from-orange-500 to-orange-600">
                <div class="flex items-center gap-3">
                    <div class="w-9 h-9 rounded-xl bg-white/20 flex items-center justify-center shrink-0">
                        <i class="fas fa-shield-halved text-white text-sm"></i>
                    </div>
                    <div>
                        <p class="font-bold text-white text-sm m-0">Two-Factor Authentication</p>
                        <p class="text-orange-200 text-xs m-0">Verify your identity</p>
                    </div>
                </div>
                <button type="button" onclick="cancelTwoFactor()"
                        class="w-8 h-8 rounded-lg bg-white/20 hover:bg-white/30 flex items-center justify-center
                               text-white transition-colors border-0 cursor-pointer shrink-0">
                    <i class="fas fa-times text-sm"></i>
                </button>
            </div>

            <!-- Body -->
            <div class="px-6 py-6">
                <div class="text-center mb-5">
                    <div class="w-14 h-14 rounded-2xl bg-orange-50 flex items-center justify-center mx-auto mb-3">
                        <i class="fas fa-mobile-screen-button text-orange-500 text-2xl"></i>
                    </div>
                    <p class="text-sm text-gray-500 m-0 leading-relaxed">
                        Enter the 6-digit code from your<br>Google Authenticator app.
                    </p>
                </div>

                <div id="twoFactorAlert" class="mb-3"></div>

                <form id="twoFactorForm" class="space-y-3">
                    <input type="text" id="twoFactorCode" name="code"
                           class="w-full py-2.5 px-4 border border-gray-300 rounded-lg text-center font-mono
                                  tracking-[0.5rem] text-xl bg-white focus:outline-none
                                  focus:border-orange-500 focus:ring-1 focus:ring-orange-400 transition-colors"
                           placeholder="000000" maxlength="6" pattern="[0-9]{6}" autocomplete="off">
                    <button type="submit" id="verify2FABtn"
                            class="w-full py-2.5 px-4 bg-orange-600 hover:bg-orange-700 text-white
                                   font-semibold text-sm rounded-lg transition-colors border-0 cursor-pointer">
                        <i class="fas fa-check mr-1"></i> Verify Code
                    </button>
                </form>

                <p class="text-center text-xs text-gray-400 mt-4 m-0">
                    <i class="fas fa-clock mr-1"></i> Code expires in 30 seconds
                </p>
            </div>


        </div>
    </div>

    <!-- jQuery + Bootstrap JS (CDN) -->
    <script src="https://code.jquery.com/jquery-3.6.0.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/bootstrap@4.6.2/dist/js/bootstrap.bundle.min.js"></script>

    <?php if ($this->session->flashdata('require_2fa')): ?>
    <script>
        document.addEventListener('DOMContentLoaded', function () {
            var m = document.getElementById('twoFactorModal');
            m.classList.remove('hidden');
            m.style.display = 'flex';
            document.getElementById('twoFactorCode').focus();
        });
    </script>
    <?php endif; ?>

    <script>
        let turnstileToken = null;
        var turnstileTesting = <?php echo (!empty($turnstile_testing) && $turnstile_testing) ? 'true' : 'false'; ?>;

        function onTurnstileSuccess(token) { turnstileToken = token; }
        function onTurnstileError() {
            turnstileToken = null;
            showAlert('danger', 'Security verification failed. Please refresh and try again.');
        }
        function onTurnstileExpired() {
            turnstileToken = null;
            showAlert('warning', 'Security verification expired. Please complete it again.');
        }

        function togglePasswordVisibility() {
            const f = document.getElementById('password');
            const i = document.getElementById('togglePasswordIcon');
            if (f.type === 'password') { f.type = 'text';     i.classList.replace('fa-eye', 'fa-eye-slash'); }
            else                       { f.type = 'password'; i.classList.replace('fa-eye-slash', 'fa-eye'); }
        }

        $(document).ready(function () {

            $('#loginForm').on('submit', function (e) {
                e.preventDefault();
                if (!turnstileToken && !turnstileTesting) {
                    showAlert('warning', 'Please complete the security verification before logging in.');
                    return;
                }
                const btn = $(this).find('button[type="submit"]');
                const orig = btn.html();
                btn.html('<i class="fas fa-spinner fa-spin mr-2"></i>Signing in…').prop('disabled', true);

                $.ajax({
                    url: '<?php echo base_url('login/login_process'); ?>',
                    type: 'POST',
                    data: $(this).serialize() + '&cf-turnstile-response=' + encodeURIComponent(turnstileToken),
                    dataType: 'json',
                    success: function (r) {
                        if (r.status === 'require_2fa') {
                            show2FAModal();
                        } else if (r.status === 'success') {
                            window.location.href = r.redirect;
                        } else {
                            showAlert('danger', r.message || 'Login failed. Please try again.');
                        }
                    },
                    error: function () { showAlert('danger', 'An error occurred. Please try again.'); },
                    complete: function () { btn.html(orig).prop('disabled', false); }
                });
            });

            $('#twoFactorForm').on('submit', function (e) {
                e.preventDefault();
                const code = $('#twoFactorCode').val().trim();
                const rememberMe = $('#customCheck').is(':checked') ? '1' : '0';
                if (code.length !== 6 || !/^\d{6}$/.test(code)) {
                    showTwoFactorAlert('danger', 'Please enter a valid 6-digit code.'); return;
                }
                const btn = $('#verify2FABtn'), orig = btn.html();
                btn.html('<i class="fas fa-spinner fa-spin mr-2"></i>Verifying…').prop('disabled', true);

                $.ajax({
                    url: '<?php echo base_url('login/verify_2fa'); ?>',
                    type: 'POST',
                    data: { code: code, remember_me: rememberMe },
                    dataType: 'json',
                    success: function (r) {
                        if (r.status === 'success') { window.location.href = r.redirect; }
                        else { showTwoFactorAlert('danger', r.message); $('#twoFactorCode').val('').focus(); }
                    },
                    error: function () {
                        showTwoFactorAlert('danger', 'An error occurred. Please try again.');
                        $('#twoFactorCode').val('').focus();
                    },
                    complete: function () { btn.html(orig).prop('disabled', false); }
                });
            });

            $('#twoFactorCode').on('input', function () { this.value = this.value.replace(/[^0-9]/g, ''); });
        });

        function showAlert(type, message) {
            const cls = { danger: 'bg-red-50 border-red-200 text-red-700', warning: 'bg-yellow-50 border-yellow-200 text-yellow-700', success: 'bg-green-50 border-green-200 text-green-700' }[type] || 'bg-blue-50 border-blue-200 text-blue-700';
            const html = `<div class="flex items-start gap-2 ${cls} border text-sm rounded-lg px-3.5 py-3 mb-4 alert-dynamic"><i class="fas fa-circle-exclamation mt-0.5 shrink-0 text-xs"></i><span>${message}</span></div>`;
            $('.alert-dynamic').remove();
            $('#loginForm').before(html);
        }

        function showTwoFactorAlert(type, message) {
            const cls = { danger: 'bg-red-50 border-red-200 text-red-700', warning: 'bg-yellow-50 border-yellow-200 text-yellow-700', success: 'bg-green-50 border-green-200 text-green-700' }[type] || 'bg-blue-50 border-blue-200 text-blue-700';
            $('#twoFactorAlert').html(`<div class="flex items-start gap-2 ${cls} border text-sm rounded-lg px-3.5 py-3"><i class="fas fa-circle-exclamation mt-0.5 shrink-0 text-xs"></i><span>${message}</span></div>`);
        }

        function show2FAModal() {
            var m = document.getElementById('twoFactorModal');
            m.classList.remove('hidden');
            m.style.display = 'flex';
            document.getElementById('twoFactorCode').focus();
        }

        function cancelTwoFactor() {
            var m = document.getElementById('twoFactorModal');
            m.classList.add('hidden');
            m.style.display = 'none';
            $('#twoFactorCode').val('');
            $('#twoFactorAlert').empty();
            $.post('<?php echo base_url('login/cancel_2fa'); ?>');
        }
    </script>

</body>
</html>
