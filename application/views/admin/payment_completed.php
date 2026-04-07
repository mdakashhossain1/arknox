<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Completed Payments</h1>
            <p class="text-base-content/60 text-sm mt-0.5">View all completed payments across all users</p>
        </div>
    </div>

    <!-- Payments Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center justify-between">
            <h2 class="font-semibold text-base-content m-0">Completed Payments List</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table id="completedPaymentsTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>User</th>
                        <th>Project</th>
                        <th>Payment Label</th>
                        <th>Payment Method</th>
                        <th>Amount</th>
                        <th>Status</th>
                        <th>Completed Date &amp; Time</th>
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
    const completedPaymentsTable = $('#completedPaymentsTable').DataTable({
        ajax: {
            url: '<?php echo base_url("Admin/get_all_completed_payments"); ?>',
            dataSrc: ''
        },
        columns: [
            {
                data: null,
                render: function (data, type, row) {
                    return row.first_name + ' ' + row.last_name + '<br><small class="text-base-content/50">' + row.email + '</small>';
                }
            },
            { data: 'project_name' },
            { data: 'label' },
            {
                data: 'payment_method',
                render: function (data, type, row) {
                    if (type === 'display') {
                        if (data === 'Razorpay') {
                            return '<span class="badge badge-primary badge-sm"><i class="fas fa-credit-card mr-1"></i>Razorpay</span>';
                        } else if (data === 'Cashfree') {
                            return '<span class="badge badge-info badge-sm"><i class="fas fa-wallet mr-1"></i>Cashfree</span>';
                        } else if (row.mode_of_payment === 'offline') {
                            return '<span class="badge badge-ghost badge-sm"><i class="fas fa-money-bill mr-1"></i>Offline</span>';
                        } else {
                            return '<span class="badge badge-ghost badge-sm">Unknown</span>';
                        }
                    }
                    return data || 'N/A';
                }
            },
            {
                data: 'amount',
                render: function (data, type, row) {
                    return '₹' + parseFloat(data).toFixed(2);
                }
            },
            {
                data: 'payment_status',
                render: function (data, type, row) {
                    return '<span class="badge badge-success badge-sm">Success</span>';
                }
            },
            {
                data: 'last_payment_date',
                render: function (data, type, row) {
                    if (type === 'display') {
                        const datetime = moment(data).format('DD MMM YYYY, h:mm A');
                        const relative = moment(data).fromNow();
                        return '<div>' + datetime + '</div><small class="text-base-content/50">' + relative + '</small>';
                    }
                    return data;
                }
            }
        ],
        order: [[6, 'desc']]
    });

    // Show payment details on row click
    $('#completedPaymentsTable tbody').on('click', 'tr', function () {
        const data = completedPaymentsTable.row(this).data();
        if (!data) return;

        let paymentMethod = 'Unknown';
        if (data.payment_method === 'Razorpay') {
            paymentMethod = '<span class="badge badge-primary badge-sm">Razorpay</span>';
        } else if (data.payment_method === 'Cashfree') {
            paymentMethod = '<span class="badge badge-info badge-sm">Cashfree</span>';
        } else if (data.mode_of_payment === 'offline') {
            paymentMethod = '<span class="badge badge-ghost badge-sm">Offline</span>';
        }

        Swal.fire({
            title: 'Payment Details',
            html: '<div class="text-left">' +
                '<p><strong>User:</strong> ' + data.first_name + ' ' + data.last_name + ' (' + data.email + ')</p>' +
                '<p><strong>Project:</strong> ' + data.project_name + '</p>' +
                '<p><strong>Payment:</strong> ' + data.label + '</p>' +
                '<p><strong>Payment Method:</strong> ' + paymentMethod + '</p>' +
                (data.transaction_id ? '<p><strong>Transaction ID:</strong> ' + data.transaction_id + '</p>' : '') +
                '<p><strong>Amount:</strong> ₹' + parseFloat(data.amount).toFixed(2) + '</p>' +
                '<p><strong>Status:</strong> Success</p>' +
                '<p><strong>Completed On:</strong> ' + moment(data.last_payment_date).format('DD MMM YYYY, h:mm A') + '<br>' +
                '<small>(' + moment(data.last_payment_date).fromNow() + ')</small></p>' +
                '</div>',
            icon: 'info',
            confirmButtonText: 'Close'
        });
    });
});
</script>
<?php end_js(); ?>
