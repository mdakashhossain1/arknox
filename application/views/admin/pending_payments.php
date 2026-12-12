<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="Pending Payments Management">
    <meta name="author" content="">
    <title>Pending Payments</title>
    <?php $this->load->view('admin/adminheadertop'); ?>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

        <!-- Custom fonts and styles -->
    <link href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i" rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">

</head>

<body id="page-top">
    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>
        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>
                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Pending Payments</h1>
                    <p class="mb-4">View and approve pending payments submitted by users.</p>

                    <!-- Pending Payments Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Pending Payments List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="pendingPaymentsTable" class="table table-bordered" width="100%"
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
                const pendingPaymentsTable = $('#pendingPaymentsTable').DataTable({
                    ajax: {
                        url: '<?php echo base_url("Admin/get_pending_payments"); ?>',
                        dataSrc: ''
                    },
                    columns: [
                        {
                            data: 'id',
                            render: function (data, type, row) {
                                return `
                        <button class="btn btn-success btn-sm approve-btn" data-id="${data}">
                            Approve
                        </button>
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

                // Approve Payment
                $('#pendingPaymentsTable').on('click', '.approve-btn', function () {
                    const paymentId = $(this).data('id');

                    Swal.fire({
                        title: 'Are you sure?',
                        text: "Do you want to approve this payment?",
                        icon: 'question',
                        showCancelButton: true,
                        confirmButtonText: 'Yes, approve it!',
                        cancelButtonText: 'Cancel'
                    }).then((result) => {
                        if (result.isConfirmed) {
                            $.ajax({
                                url: '<?php echo base_url("Admin/approve_payment"); ?>/' + paymentId,
                                type: 'POST',
                                dataType: 'json',
                                success: function (response) {
                                    if (response.status === 'success') {
                                        Swal.fire({
                                            title: 'Approved!',
                                            text: 'Payment has been approved.',
                                            icon: 'success',
                                            confirmButtonText: 'OK'
                                        }).then((result) => {
                                            // Refresh the table after the user clicks OK
                                            pendingPaymentsTable.ajax.reload();
                                        });
                                    } else {
                                        Swal.fire('Error!', response.message || 'Failed to approve payment.', 'error');
                                    }
                                },
                                error: function (xhr, status, error) {
                                    console.error("AJAX Error:", error);
                                    Swal.fire('Error!', 'An unexpected error occurred.', 'error');
                                }
                            });
                        }
                    });
                });
            });
        </script>

            <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>