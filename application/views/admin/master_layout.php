<?php defined('BASEPATH') OR exit('No direct script access allowed'); ?>
<!DOCTYPE html>
<html lang="en" data-theme="light">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <title><?php echo isset($title) ? $title : 'Admin Panel | ARknox'; ?></title>

    <!-- Favicon -->
    <?php $this->load->view('admin/adminheadertop'); ?>

    <!-- daisyUI (includes all component styles + themes) -->
    <link href="https://cdn.jsdelivr.net/npm/daisyui@4.12.10/dist/full.min.css" rel="stylesheet" type="text/css" />

    <!-- Tailwind Play CDN — preflight disabled to avoid conflicting with Bootstrap in content views -->
    <script src="https://cdn.tailwindcss.com"></script>
    <script>
        tailwind.config = { corePlugins: { preflight: false } };
    </script>

    <!-- Font Awesome 6 -->
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css">

    <!-- Bootstrap 4 (local) — loaded after Tailwind so Bootstrap wins for content-view components -->
    <link rel="stylesheet" href="<?php echo base_url('assets/css/bootstrap.min.css'); ?>">

    <!-- DataTables Bootstrap 4 -->
    <link rel="stylesheet" href="https://cdn.datatables.net/1.13.6/css/dataTables.bootstrap4.min.css">

    <!-- Alpine.js — x-cloak hides elements until Alpine boots (prevents flash) -->
    <style>[x-cloak] { display: none !important; }</style>

    <!-- Page-specific CSS from views -->
    <?php echo isset($additional_css) ? $additional_css : ''; ?>
</head>

<body class="bg-base-200">

    <!-- daisyUI Drawer Layout -->
    <div class="drawer lg:drawer-open min-h-screen">
        <input id="admin-drawer" type="checkbox" class="drawer-toggle" />

        <!-- ==================== CONTENT AREA ==================== -->
        <div class="drawer-content flex flex-col">

            <!-- Topnav -->
            <?php $this->load->view('admin/topnav'); ?>

            <!-- Page Content -->
            <main class="flex-1 p-5">
                <?php echo $content; ?>
            </main>

            <!-- Footer -->
            <footer class="footer footer-center p-4 bg-base-100 border-t border-base-200 text-base-content/60 text-sm">
                <div class="w-full flex flex-wrap justify-between items-center gap-2 px-2">
                    <span>&copy; Copyrights 2024 &ndash; <?= date('Y'); ?>. All rights reserved by Arknox Technology.</span>
                    <span>Designed &amp; Developed with &#10084; by Arknox Technology</span>
                </div>
            </footer>

        </div>
        <!-- End Content Area -->

        <!-- ==================== SIDEBAR ==================== -->
        <div class="drawer-side z-[1000]">
            <label for="admin-drawer" aria-label="close sidebar" class="drawer-overlay !fixed !inset-0 !p-0 !m-0 lg:!hidden"></label>
            <?php $this->load->view('admin/sidebar'); ?>
        </div>
        <!-- End Sidebar -->

    </div>
    <!-- End Drawer -->

    <!-- Scroll to Top -->
    <button id="scrollToTop"
            class="fixed bottom-6 right-6 btn btn-circle bg-orange-600 hover:bg-orange-700 text-white border-none shadow-lg hidden z-50"
            onclick="window.scrollTo({top:0,behavior:'smooth'})">
        <i class="fas fa-angle-up text-xl"></i>
    </button>

    <!-- jQuery (local) -->
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>

    <!-- Bootstrap 4 JS (local) -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>

    <!-- DataTables -->
    <script src="https://cdn.datatables.net/1.13.6/js/jquery.dataTables.min.js"></script>
    <script src="https://cdn.datatables.net/1.13.6/js/dataTables.bootstrap4.min.js"></script>

    <!-- Chart.js -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/Chart.js/2.9.4/Chart.min.js"></script>

    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <!-- htmx — HTML attributes drive all HTTP requests; no per-page JS files needed -->
    <script src="https://unpkg.com/htmx.org@2.0.4/dist/htmx.min.js"></script>
    <!-- Global: every hx-confirm across the entire admin uses SweetAlert2 instead of browser confirm() -->
    <script>
        document.addEventListener('htmx:confirm', function (e) {
            if (!e.detail.question) return;
            e.preventDefault();
            Swal.fire({
                title              : 'Are you sure?',
                text               : e.detail.question,
                icon               : 'warning',
                showCancelButton   : true,
                confirmButtonColor : '#d33',
                confirmButtonText  : 'Yes, continue!'
            }).then(({ isConfirmed }) => { if (isConfirmed) e.detail.issueRequest(true); });
        });
    </script>

    <!-- Moment.js (required by script.php) -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/moment.js/2.29.4/moment.min.js"></script>

    <!-- base_url JS variable for AJAX calls -->
    <?php echo base_url_script(); ?>

    <!-- Page-specific JS from views -->
    <?php echo isset($additional_js) ? $additional_js : ''; ?>

    <!-- Notifications, Messages, Real-time Clock -->
    <?php $this->load->view('admin/script'); ?>

    <!-- Alpine.js — must load AFTER jQuery/Bootstrap so defer keeps correct order -->
    <script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.14.1/dist/cdn.min.js"></script>

    <!-- Scroll to Top visibility -->
    <script>
        window.addEventListener('scroll', function () {
            document.getElementById('scrollToTop').classList.toggle('hidden', window.scrollY < 100);
        });
    </script>

</body>

</html>
