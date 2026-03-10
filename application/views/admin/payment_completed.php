<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="All Completed Payments Management">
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
        .status-success {
            background-color: #d4edda;
            color: #155724;
        }
        .payment-details {
            cursor: pointer;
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
                    <h1 class="h3 mb-2 text-gray-800">All Completed Payments</h1>
                    <p class="mb-4">View all completed payments across all users.</p>

                    <!-- All Completed Payments Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Completed Payments List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="completedPaymentsTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>User</th>
                                            <th>Project</th>
                                            <th>Payment Label</th>
                                            <th>Payment Method</th>
                                            <th>Amount</th>
                                            <th>Status</th>
                                            <th>Completed Date & Time</th>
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
                const completedPaymentsTable = $('#completedPaymentsTable').DataTable({
                    ajax: {
                        url: '<?php echo base_url("Admin/get_all_completed_payments"); ?>',
                        dataSrc: ''
                    },
                    columns: [
                        { 
                            data: null,
                            render: function (data, type, row) {
                                return `${row.first_name} ${row.last_name}<br><small>${row.email}</small>`;
                            }
                        },
                        { data: 'project_name' },
                        { data: 'label' },
                        {
                            data: 'payment_method',
                            render: function(data, type, row) {
                                if (type === 'display') {
                                    // Show payment method with icon and badge
                                    if (data === 'Razorpay') {
                                        return '<span class="badge badge-primary"><i class="fas fa-credit-card"></i> Razorpay</span>';
                                    } else if (data === 'Cashfree') {
                                        return '<span class="badge badge-info"><i class="fas fa-wallet"></i> Cashfree</span>';
                                    } else if (row.mode_of_payment === 'offline') {
                                        return '<span class="badge badge-secondary"><i class="fas fa-money-bill"></i> Offline</span>';
                                    } else {
                                        return '<span class="badge badge-secondary">Unknown</span>';
                                    }
                                }
                                return data || 'N/A';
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
                                return `<span class="payment-status status-success">Success</span>`;
                            }
                        },
                        {
                            data: 'last_payment_date',
                            render: function(data, type, row) {
                                if (type === 'display') {
                                    // Show exact datetime with relative time
                                    const datetime = moment(data).format('DD MMM YYYY, h:mm A');
                                    const relative = moment(data).fromNow();
                                    return `<div>${datetime}</div><small class="text-muted">${relative}</small>`;
                                }
                                return data;
                            }
                        }
                    ],
                    order: [[6, 'desc']] // Sort by last payment date descending
                });

                // Show payment details on row click
                $('#completedPaymentsTable tbody').on('click', 'tr', function () {
                    const data = completedPaymentsTable.row(this).data();
                    
                    // Determine payment method display
                    let paymentMethod = 'Unknown';
                    if (data.payment_method === 'Razorpay') {
                        paymentMethod = '<span class="badge badge-primary">Razorpay</span>';
                    } else if (data.payment_method === 'Cashfree') {
                        paymentMethod = '<span class="badge badge-info">Cashfree</span>';
                    } else if (data.mode_of_payment === 'offline') {
                        paymentMethod = '<span class="badge badge-secondary">Offline</span>';
                    }

                    Swal.fire({
                        title: 'Payment Details',
                        html: `
                            <div class="text-left">
                                <p><strong>User:</strong> ${data.first_name} ${data.last_name} (${data.email})</p>
                                <p><strong>Project:</strong> ${data.project_name}</p>
                                <p><strong>Payment:</strong> ${data.label}</p>
                                <p><strong>Payment Method:</strong> ${paymentMethod}</p>
                                ${data.transaction_id ? `<p><strong>Transaction ID:</strong> ${data.transaction_id}</p>` : ''}
                                <p><strong>Amount:</strong> ₹${parseFloat(data.amount).toFixed(2)}</p>
                                <p><strong>Status:</strong> Success</p>
                                <p><strong>Completed On:</strong> ${moment(data.last_payment_date).format('DD MMM YYYY, h:mm A')}<br>
                                <small class="text-muted">(${moment(data.last_payment_date).fromNow()})</small></p>
                            </div>
                        `,
                        icon: 'info',
                        confirmButtonText: 'Close'
                    });
                });
            });
        </script>

            <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
