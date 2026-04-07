<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

                    <h1 class="h3 mb-2 text-gray-800">Pending Payments</h1>
                    <p class="mb-4">View and approve pending payments submitted by users.</p>

                    <!-- Pending Payments Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Pending Payments List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="pendingPaymentsTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%"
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

<?php start_js(); ?>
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
<?php end_js(); ?>
