<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="Rejected Payments Management">
    <meta name="author" content="">
    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop'); ?>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
</head>

<body id="page-top">
    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>
        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>
                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Rejected Payments</h1>
                    <p class="mb-4">View and approve Rejected payments submitted by users.</p>

                    <!-- Rejected Payments Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Rejected Payments List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="RejectedPaymentsTable" class="table table-bordered" width="100%"
                                    cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>Actions</th>
                                            <th>User Email</th>
                                            <th>Name</th>
                                            <th>UFT Number</th>
                                            <th>Amount</th>
                                            <th>Screenshot</th>
                                            <th>Created At</th>
                                            <th>Status</th>
                                        </tr>
                                    </thead>
                                    <tbody></tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                </div>
                <?php $this->load->view('admin/footer'); ?>
            </div>
        </div>

        <!-- JavaScript imports -->
        <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
        <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
        <script>
            $(document).ready(function () {
                const RejectedPaymentsTable = $('#RejectedPaymentsTable').DataTable({
                    ajax: {
                        url: '<?php echo base_url("admin/get_rejected_payments"); ?>',
                        dataSrc: ''
                    },
                    columns: [
                        {
                            data: 'id',
                            render: function (data, type, row) {
                                return `
                        <a href="<?php echo base_url('Uploads/screenshots/'); ?>${row.screenshot}" target="_blank" class="btn btn-info btn-sm">View Screenshot</a>
                    `;
                            }
                        },
                        { data: 'user_email' },
                        { data: 'name' },
                        { data: 'uft_number' },
                        { data: 'amount' },
                        { data: 'screenshot' },
                        { data: 'created_at' },
                        { data: 'status' }
                    ]
                });
            });
        </script>

            <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>