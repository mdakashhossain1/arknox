<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo html_escape($title); ?></title>
    <?php $this->load->view('admin/adminheadertop'); ?>
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">
</head>
<body id="page-top">
<div id="wrapper">
    <?php $this->load->view('admin/sidebar'); ?>
    <div id="content-wrapper" class="d-flex flex-column">
        <div id="content">
            <?php $this->load->view('admin/topnav'); ?>
            <div class="container-fluid">
                <h1 class="h3 mb-1 text-gray-800"><i class="fas fa-chart-line mr-2"></i>SEO Services</h1>
                <p class="mb-4 text-muted">Each month a bill is created on the billing day from the current monthly amount. The client pays it from Pending Payments and gets the invoice by email.</p>

                <div class="card shadow mb-4">
                    <div class="card-header py-3"><h6 class="m-0 font-weight-bold text-primary"><i class="fas fa-plus-circle mr-1"></i>Add SEO client</h6></div>
                    <div class="card-body">
                        <form id="seoCreateForm" class="form-row">
                            <div class="form-group col-md-3">
                                <label for="seoUser"><i class="fas fa-user mr-1"></i>Client</label>
                                <select id="seoUser" name="user_id" class="form-control" required>
                                    <option value="">Choose a client</option>
                                    <?php foreach ($users as $u): ?>
                                        <option value="<?php echo (int) $u->id; ?>"><?php echo html_escape(trim($u->first_name . ' ' . $u->last_name) . ' (' . $u->email . ')'); ?></option>
                                    <?php endforeach; ?>
                                </select>
                            </div>
                            <div class="form-group col-md-3">
                                <label for="seoName"><i class="fas fa-tag mr-1"></i>Service name</label>
                                <input id="seoName" name="service_name" class="form-control" maxlength="120" value="SEO Service">
                            </div>
                            <div class="form-group col-md-2">
                                <label for="seoAmount"><i class="fas fa-rupee-sign mr-1"></i>Monthly amount</label>
                                <input id="seoAmount" name="monthly_amount" type="number" min="1" max="1000000" step="0.01" class="form-control" required>
                            </div>
                            <div class="form-group col-md-2">
                                <label for="seoStart"><i class="fas fa-calendar-day mr-1"></i>First bill date</label>
                                <input id="seoStart" name="start_date" type="date" class="form-control" value="<?php echo date('Y-m-d'); ?>" required>
                            </div>
                            <div class="form-group col-md-2">
                                <label for="seoGst"><i class="fas fa-percent mr-1"></i>GST</label>
                                <select id="seoGst" name="gst_applicable" class="form-control">
                                    <option value="1">Add 18% GST</option>
                                    <option value="0">No GST</option>
                                </select>
                            </div>
                            <div class="col-12">
                                <button type="submit" class="btn btn-primary"><i class="fas fa-save mr-1"></i>Add service</button>
                                <small class="text-muted ml-2">Bills are created on the same day each month (days 29-31 use the 28th).</small>
                            </div>
                        </form>
                    </div>
                </div>

                <div class="card shadow mb-4">
                    <div class="card-header py-3"><h6 class="m-0 font-weight-bold text-primary"><i class="fas fa-list mr-1"></i>SEO clients</h6></div>
                    <div class="card-body">
                        <div class="table-responsive">
                            <table class="table table-bordered" id="seoTable" width="100%">
                                <thead>
                                <tr>
                                    <th>Client</th><th>Service</th><th>Monthly amount</th><th>Bill day</th><th>Status</th><th>This month</th><th>Actions</th>
                                </tr>
                                </thead>
                                <tbody>
                                <?php foreach ($services as $s): ?>
                                    <?php
                                    $statusLabel = ['active' => ['Active', 'success'], 'hold' => ['Paused', 'warning'], 'success' => ['Stopped', 'secondary']][$s['project_status']] ?? [$s['project_status'], 'light'];
                                    ?>
                                    <tr>
                                        <td><?php echo html_escape(trim($s['first_name'] . ' ' . $s['last_name'])); ?><br><small class="text-muted"><?php echo html_escape($s['email']); ?></small></td>
                                        <td><?php echo html_escape($s['project_name']); ?><br><small class="text-muted"><?php echo $s['gst_applicable'] ? '+ 18% GST' : 'No GST'; ?></small></td>
                                        <td>&#8377;<?php echo number_format($s['monthly_amount'], 2); ?></td>
                                        <td><?php echo (int) $s['billing_day']; ?></td>
                                        <td><span class="badge badge-<?php echo $statusLabel[1]; ?>"><?php echo html_escape($statusLabel[0]); ?></span></td>
                                        <td>
                                            <?php if ($s['current_period_id']): ?>
                                                &#8377;<?php echo number_format($s['current_amount'], 2); ?>
                                                <span class="badge badge-<?php echo $s['current_status'] === 'success' ? 'success' : 'warning'; ?>"><?php echo $s['current_status'] === 'success' ? 'Paid' : 'Unpaid'; ?></span>
                                            <?php else: ?>
                                                <span class="text-muted">Not billed yet</span>
                                            <?php endif; ?>
                                        </td>
                                        <td class="text-nowrap">
                                            <button class="btn btn-sm btn-primary js-amount" data-id="<?php echo (int) $s['id']; ?>" data-amount="<?php echo html_escape($s['monthly_amount']); ?>"><i class="fas fa-edit mr-1"></i>Amount</button>
                                            <button class="btn btn-sm btn-info js-months" data-id="<?php echo (int) $s['id']; ?>" data-name="<?php echo html_escape($s['project_name']); ?>"><i class="fas fa-calendar-alt mr-1"></i>Months</button>
                                            <?php if ($s['project_status'] === 'active'): ?>
                                                <button class="btn btn-sm btn-warning js-status" data-id="<?php echo (int) $s['id']; ?>" data-status="hold"><i class="fas fa-pause mr-1"></i>Pause</button>
                                            <?php else: ?>
                                                <button class="btn btn-sm btn-success js-status" data-id="<?php echo (int) $s['id']; ?>" data-status="active"><i class="fas fa-play mr-1"></i>Resume</button>
                                            <?php endif; ?>
                                            <?php if ($s['project_status'] !== 'success'): ?>
                                                <button class="btn btn-sm btn-outline-danger js-status" data-id="<?php echo (int) $s['id']; ?>" data-status="success"><i class="fas fa-stop mr-1"></i>Stop</button>
                                            <?php endif; ?>
                                            <button class="btn btn-sm btn-danger js-delete" data-id="<?php echo (int) $s['id']; ?>" data-name="<?php echo html_escape($s['project_name']); ?>"><i class="fas fa-trash mr-1"></i>Delete</button>
                                        </td>
                                    </tr>
                                <?php endforeach; ?>
                                </tbody>
                            </table>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <?php $this->load->view('admin/footer'); ?>
    </div>
</div>

<div class="modal fade" id="monthsModal" tabindex="-1" role="dialog" aria-hidden="true">
    <div class="modal-dialog modal-lg" role="document">
        <div class="modal-content">
            <div class="modal-header">
                <h5 class="modal-title"><i class="fas fa-calendar-alt mr-2"></i><span id="monthsTitle"></span></h5>
                <button type="button" class="close" data-dismiss="modal" aria-label="Close"><span aria-hidden="true">&times;</span></button>
            </div>
            <div class="modal-body">
                <table class="table table-sm">
                    <thead><tr><th>Month</th><th>Amount</th><th>Pay by</th><th>Status</th><th></th></tr></thead>
                    <tbody id="monthsBody"></tbody>
                </table>
            </div>
        </div>
    </div>
</div>

<script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
<script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
<script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
<script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
<script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
<script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
<script>
    $(function () {
        const csrf = <?php echo json_encode($csrf); ?>;
        const base = <?php echo json_encode(base_url('admin/seo_services/')); ?>;
        $('#seoTable').DataTable({order: []});

        function post(action, data) {
            return $.post(base + action, Object.assign({csrf: csrf}, data), null, 'json')
                .then(res => res, xhr => xhr.responseJSON || {status: 'error', message: 'Could not reach the server. Please try again.'})
                .then(res => {
                    if (res.status !== 'success') {
                        Swal.fire('Not saved', res.message, 'error');
                        return Promise.reject(res);
                    }
                    return res;
                });
        }

        function done(res) {
            Swal.fire({icon: 'success', title: res.message, timer: 1200, showConfirmButton: false}).then(() => location.reload());
        }

        $('#seoCreateForm').on('submit', function (e) {
            e.preventDefault();
            const data = Object.fromEntries(new FormData(this));
            post('create', data).then(done);
        });

        $('#seoTable').on('click', '.js-amount', function () {
            const id = $(this).data('id');
            Swal.fire({
                title: 'Monthly amount',
                html: '<input id="swAmount" type="number" min="1" max="1000000" step="0.01" class="swal2-input" value="' + $(this).data('amount') + '">' +
                    '<label class="d-block mt-2"><input id="swApply" type="checkbox"> Also change this month\'s unpaid bill</label>',
                showCancelButton: true,
                confirmButtonText: 'Save',
                preConfirm: () => ({monthly_amount: $('#swAmount').val(), apply_to_unpaid: $('#swApply').is(':checked') ? '1' : '0'})
            }).then(r => r.isConfirmed && post('amount', Object.assign({service_id: id}, r.value)).then(done));
        });

        $('#seoTable').on('click', '.js-status', function () {
            const id = $(this).data('id');
            const status = $(this).data('status');
            const text = {hold: 'Pause this service? No new bills until you resume.', active: 'Resume this service?', success: 'Stop this service? No more bills will be created.'}[status];
            Swal.fire({title: text, icon: 'question', showCancelButton: true, confirmButtonText: 'Yes'})
                .then(r => r.isConfirmed && post('status', {service_id: id, status: status}).then(done));
        });

        $('#seoTable').on('click', '.js-delete', function () {
            const id = $(this).data('id');
            Swal.fire({title: 'Delete ' + $(this).data('name') + '?', text: 'The service and its unpaid bills will be removed. This cannot be undone.', icon: 'warning', showCancelButton: true, confirmButtonText: 'Delete', confirmButtonColor: '#e74a3b'})
                .then(r => r.isConfirmed && post('delete', {service_id: id}).then(done));
        });

        function money(v) {
            return '₹' + Number(v).toLocaleString('en-IN', {minimumFractionDigits: 2, maximumFractionDigits: 2});
        }

        function loadMonths(id) {
            $.getJSON(base + 'periods/' + id).then(res => {
                const body = $('#monthsBody').empty();
                if (!res.periods || !res.periods.length) {
                    body.append($('<tr>').append($('<td colspan="5" class="text-muted">').text('No bills yet.')));
                    return;
                }
                res.periods.forEach(p => {
                    const paid = p.payment_status === 'success';
                    const row = $('<tr>')
                        .append($('<td>').text(p.label || p.billing_month || ''))
                        .append($('<td>').text(money(p.amount)))
                        .append($('<td>').text(p.last_payment_date || ''))
                        .append($('<td>').append($('<span class="badge">').addClass(paid ? 'badge-success' : 'badge-warning').text(paid ? 'Paid' : p.payment_status === 'pending' ? 'Unpaid' : p.payment_status)));
                    const cell = $('<td class="text-right">');
                    if (p.payment_status === 'pending') {
                        cell.append($('<button class="btn btn-sm btn-outline-primary"><i class="fas fa-edit mr-1"></i>Change</button>').on('click', () => {
                            Swal.fire({title: 'Amount for ' + (p.label || 'this month'), input: 'number', inputValue: p.amount, inputAttributes: {min: 1, max: 1000000, step: '0.01'}, showCancelButton: true, confirmButtonText: 'Save'})
                                .then(r => r.isConfirmed && post('period_amount', {period_id: p.id, amount: r.value}).then(() => loadMonths(id)));
                        }));
                    }
                    body.append(row.append(cell));
                });
            });
        }

        $('#seoTable').on('click', '.js-months', function () {
            $('#monthsTitle').text($(this).data('name'));
            loadMonths($(this).data('id'));
            $('#monthsModal').modal('show');
        });
    });
</script>
<?php $this->load->view('admin/script'); ?>
</body>
</html>
