<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop') ?>
    <!-- Custom fonts and styles for the admin dashboard -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <style>
        .log-content {
            background-color: #f8f9fc;
            border-radius: 5px;
            padding: 15px;
            font-family: monospace;
            white-space: pre-wrap;
            font-size: 12px;
            max-height: 600px;
            overflow-y: auto;
        }
    </style>
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <!-- Begin Page Content -->
                <div class="container-fluid">

                    <!-- Page Heading -->
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">View Cron Log #<?php echo $log['id']; ?></h1>
                        <div>
                            <a href="<?php echo base_url('crontest'); ?>" class="d-none d-sm-inline-block btn btn-sm btn-secondary shadow-sm mr-2">
                                <i class="fas fa-arrow-left fa-sm text-white-50"></i> Back to Testing Area
                            </a>
                            <button id="copyLog" class="d-none d-sm-inline-block btn btn-sm btn-primary shadow-sm mr-2">
                                <i class="fas fa-copy fa-sm text-white-50"></i> Copy Log
                            </button>
                            <button id="deleteLog" class="d-none d-sm-inline-block btn btn-sm btn-danger shadow-sm">
                                <i class="fas fa-trash fa-sm text-white-50"></i> Delete Log
                            </button>
                        </div>
                    </div>

                    <!-- Log Details Card -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Log Details</h6>
                        </div>
                        <div class="card-body">
                            <div class="row mb-3">
                                <div class="col-md-6">
                                    <p><strong>Log ID:</strong> <?php echo $log['id']; ?></p>
                                </div>
                                <div class="col-md-6">
                                    <p><strong>Created At:</strong> <?php echo date('M d, Y H:i:s', strtotime($log['created_at'])); ?></p>
                                </div>
                            </div>

                            <div class="log-content">
                                <?php echo htmlspecialchars($log['log_content']); ?>
                            </div>
                        </div>
                    </div>

                </div>
                <!-- /.container-fluid -->

            </div>
            <!-- End of Main Content -->

            <?php $this->load->view('admin/footer'); ?>
        </div>
        <!-- End of Content Wrapper -->

    </div>
    <!-- End of Page Wrapper -->

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>

    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>

    <script>
        $(document).ready(function() {
            // Copy log to clipboard
            $('#copyLog').on('click', function() {
                const logContent = $('.log-content').text();

                // Create a temporary textarea element
                const textarea = document.createElement('textarea');
                textarea.value = logContent;
                document.body.appendChild(textarea);

                // Select and copy the text
                textarea.select();
                document.execCommand('copy');

                // Remove the textarea
                document.body.removeChild(textarea);

                // Show a success message
                alert('Log copied to clipboard!');
            });

            // Delete log with confirmation
            $('#deleteLog').on('click', function() {
                if (confirm('Are you sure you want to delete this log? This action cannot be undone.')) {
                    window.location.href = '<?php echo base_url('crontest/delete_log/' . $log['id']); ?>';
                }
            });
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
