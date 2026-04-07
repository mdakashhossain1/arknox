<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<div>
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Rejected Payments</h1>
            <p class="text-base-content/60 text-sm mt-0.5">View offline payments that were rejected</p>
        </div>
    </div>

    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300">
            <h2 class="font-semibold text-base-content m-0">Rejected Payments List</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table id="RejectedPaymentsTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>Actions</th>
                        <th>User Email</th>
                        <th>Name</th>
                        <th>UFT Number</th>
                        <th>Amount</th>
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
    $('#RejectedPaymentsTable').DataTable({
        ajax: {
            url: '<?php echo base_url("admin/get_rejected_payments"); ?>',
            dataSrc: ''
        },
        columns: [
            {
                data: 'id',
                render: function (data, type, row) {
                    return `<a href="<?php echo base_url('Uploads/screenshots/'); ?>${row.screenshot}" target="_blank" class="btn btn-sm btn-ghost border border-base-300 text-xs"><i class="fas fa-image mr-1"></i>View Screenshot</a>`;
                }
            },
            { data: 'user_email' },
            { data: 'name' },
            { data: 'uft_number' },
            { data: 'amount' },
            { data: 'created_at' },
            {
                data: 'status',
                render: function(data) {
                    return '<span class="badge badge-error badge-sm">' + data + '</span>';
                }
            }
        ]
    });
});
</script>
<?php end_js(); ?>
