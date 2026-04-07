<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

<?php start_css(); ?>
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
<?php end_css(); ?>

                    <h1 class="h3 mb-2 text-gray-800">All Pending Payments</h1>
                    <p class="mb-4">View and manage all pending payments across all users. Send payment reminders to users with pending payments.</p>

                    <!-- All Pending Payments Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Pending Payments List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="pendingPaymentsTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%" cellspacing="0">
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

<?php start_js(); ?>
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
<?php end_js(); ?>
