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
    <!-- Bootstrap 4 CSS -->
    <link rel="stylesheet" href="<?php echo base_url(); ?>assets/css/bootstrap.min.css">

    <style>
        body { background-color: #f3f4f6; }
        input:focus { box-shadow: none !important; }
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

            <!-- Icon -->
            <div class="w-11 h-11 rounded-xl bg-orange-50 flex items-center justify-center mb-4">
                <i class="fas fa-key text-orange-500 text-base"></i>
            </div>

            <h2 class="text-lg font-semibold text-gray-900 mb-0.5">Forgot your password?</h2>
            <p class="text-gray-400 text-sm mb-6">Enter your email and we'll send you an OTP to reset it.</p>

            <!-- Flash messages -->
            <?php if ($this->session->flashdata('error')): ?>
                <div class="flex items-start gap-2 bg-red-50 border border-red-200 text-red-700 text-sm rounded-lg px-3.5 py-3 mb-5">
                    <i class="fas fa-circle-exclamation mt-0.5 shrink-0 text-xs"></i>
                    <span><?php echo $this->session->flashdata('error'); ?></span>
                </div>
            <?php endif; ?>

            <?php if ($this->session->flashdata('success')): ?>
                <div class="flex items-start gap-2 bg-green-50 border border-green-200 text-green-700 text-sm rounded-lg px-3.5 py-3 mb-5">
                    <i class="fas fa-circle-check mt-0.5 shrink-0 text-xs"></i>
                    <span><?php echo $this->session->flashdata('success'); ?></span>
                </div>
            <?php endif; ?>

            <?php if (validation_errors()): ?>
                <div class="flex items-start gap-2 bg-red-50 border border-red-200 text-red-700 text-sm rounded-lg px-3.5 py-3 mb-5">
                    <i class="fas fa-circle-exclamation mt-0.5 shrink-0 text-xs"></i>
                    <span><?php echo validation_errors(); ?></span>
                </div>
            <?php endif; ?>

            <form method="post" action="<?php echo base_url('forgotpassword/send_otp'); ?>" class="space-y-4">

                <div>
                    <p class="text-sm font-medium text-gray-700 mb-1.5">Email Address</p>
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

                <button type="submit"
                        class="w-full py-2.5 px-4 bg-orange-600 hover:bg-orange-700 text-white font-semibold
                               text-sm rounded-lg transition-colors border-0 shadow-sm">
                    <i class="fas fa-paper-plane mr-1.5"></i> Send OTP
                </button>

            </form>

        </div>

        <!-- Footer -->
        <div class="flex items-center justify-between mt-5 text-sm text-gray-500">
            <a href="<?php echo base_url('login'); ?>"
               class="flex items-center gap-1 hover:text-orange-600 transition-colors !no-underline">
                <i class="fas fa-arrow-left text-xs"></i> Back to sign in
            </a>
            <a href="<?php echo base_url('register'); ?>"
               class="hover:text-orange-600 transition-colors !no-underline">
                Create an account
            </a>
        </div>

    </div>

    <!-- jQuery + Bootstrap JS (CDN) -->
    <script src="https://code.jquery.com/jquery-3.6.0.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/bootstrap@4.6.2/dist/js/bootstrap.bundle.min.js"></script>

</body>
</html>
