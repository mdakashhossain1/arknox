<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="All Pending Payments Management">
    <meta name="author" content="">
    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop'); ?>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">
    <style>
        .payment-status {
            padding: 5px 10px;
            border-radius: 4px;
            font-weight: bold;
        }
        .status-pending {
            background-color: #ffeeba;
            color: #856404;
        }
        .btn-send-reminder {
            background-color: #4e73df;
            color: white;
        }
        .btn-send-reminder:hover {
            background-color: #2e59d9;
            color: white;
        }
    </style>
</head>

<body id="page-top">
    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>
        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>
                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">All Pending Payments</h1>
                    <p class="mb-4">View and manage all pending payments across all users. Send payment reminders to users with pending payments.</p>

                    <!-- All Pending Payments Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Pending Payments List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="pendingPaymentsTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>Actions</th>
                                            <th>User</th>
                                            <th>Project</th>
                                            <th>Payment Label</th>
                                            <th>Due Date</th>
                                            <th>Amount</th>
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
        <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
        <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
        <script src="https://cdnjs.cloudflare.com/ajax/libs/moment.js/2.29.1/moment.min.js"></script>
        <script>
            $(document).ready(function () {
                const pendingPaymentsTable = $('#pendingPaymentsTable').DataTable({
                    ajax: {
                        url: '<?php echo base_url("Admin/get_all_pending_payments"); ?>',
                        dataSrc: ''
                    },
                    columns: [
                        {
                            data: 'user_id',
                            render: function (data, type, row) {
                                return `
                                    <button class="btn btn-primary btn-sm send-reminder-btn" data-id="${data}">
                                        <i class="fas fa-envelope mr-1"></i> Send Reminder
                                    </button>
                                `;
                            }
                        },
                        { 
                            data: null,
                            render: function (data, type, row) {
                                return `${row.first_name} ${row.last_name}<br><small>${row.email}</small>`;
                            }
                        },
                        { data: 'project_name' },
                        { data: 'label' },
                        { 
                            data: 'payment_date',
                            render: function(data, type, row) {
                                if (type === 'display') {
                                    return moment(data).format('DD MMM YYYY');
                                }
                                return data;
                            }
                        },
                        { 
                            data: 'amount',
                            render: function(data, type, row) {
                                return `₹${parseFloat(data).toFixed(2)}`;
                            }
                        },
                        { 
                            data: 'payment_status',
                            render: function(data, type, row) {
                                return `<span class="payment-status status-pending">Pending</span>`;
                            }
                        }
                    ],
                    order: [[4, 'asc']] // Sort by payment date ascending
                });

                // Send Payment Reminder
                $('#pendingPaymentsTable').on('click', '.send-reminder-btn', function () {
                    const userId = $(this).data('id');

                    Swal.fire({
                        title: 'Send Payment Reminder',
                        text: "Do you want to send a payment reminder email to this user?",
                        icon: 'question',
                        showCancelButton: true,
                        confirmButtonText: 'Yes, send reminder',
                        cancelButtonText: 'Cancel'
                    }).then((result) => {
                        if (result.isConfirmed) {
                            // Show loading state
                            Swal.fire({
                                title: 'Sending...',
                                text: 'Sending payment reminder email',
                                allowOutsideClick: false,
                                didOpen: () => {
                                    Swal.showLoading();
                                }
                            });

                            $.ajax({
                                url: '<?php echo base_url("Admin/send_payment_reminder"); ?>',
                                type: 'POST',
                                data: { user_id: userId },
                                dataType: 'json',
                                success: function (response) {
                                    if (response.status === 'success') {
                                        Swal.fire({
                                            title: 'Sent!',
                                            text: 'Payment reminder email has been sent.',
                                            icon: 'success',
                                            confirmButtonText: 'OK'
                                        });
                                    } else {
                                        Swal.fire('Error!', response.message || 'Failed to send payment reminder.', 'error');
                                    }
                                },
                                error: function () {
                                    Swal.fire('Error!', 'An error occurred while sending the payment reminder.', 'error');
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
