<?php
start_css();
?>
<style>
.status-completed {
    background-color: #28a745;
    color: #fff;
    padding: 5px 10px;
    border-radius: 12px;
    display: inline-block;
}
</style>
<?php
end_css();
?>

<h1 class="h3 mb-2 text-gray-800">Completed Payments</h1>
<p class="mb-4">List of your completed payments for all projects.</p>

<!-- Payment Statistics Cards -->
<div class="row mb-4">
    <!-- Pending Payments Card -->
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card border-left-warning shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                            Pending Payments</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            <?php echo isset($total_pending_payments) ? $total_pending_payments : 0; ?>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-clock fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Completed Payments Card -->
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card border-left-success shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                            Completed Payments</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            <?php echo isset($total_completed_payments) ? $total_completed_payments : 0; ?>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-check-circle fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Active Projects Card -->
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card border-left-primary shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-primary text-uppercase mb-1">
                            Active Projects</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            <?php echo isset($total_active_projects) ? $total_active_projects : 0; ?>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-project-diagram fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Total Completed Amount Card -->
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card border-left-success shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                            Total Completed Amount</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            ₹<?php echo isset($total_payment_amount_completed) ? number_format($total_payment_amount_completed, 2) : '0.00'; ?>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-rupee-sign fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>
</div>

<!-- DataTable to Display Records -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Completed Payments</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="projectsTable" class="table table-bordered" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Project Order ID</th>
                        <th>Project Name</th>
                        <th>Amount</th>
                        <th>Payment Date</th>
                        <th>Completed Date</th>
                        <th>Mode of Payment</th>
                        <th>Status</th>
                        <th>Invoice</th>
                    </tr>
                </thead>
                <tbody>
                    <?php if (!empty($payments)): ?>
                        <?php foreach ($payments as $payment): ?>
                            <tr>
                                <td><?php echo $payment['id']; ?></td>
                                <td><?php echo $payment['project_order_id']; ?></td>
                                <td><?php echo $payment['project_name'] ?></td>
                                <td>₹<?php echo number_format($payment['amount'], 2); ?></td>
                                <td class="payment-date"><?php echo $payment['payment_date']; ?></td>
                                <td class="last-payment-date"><?php echo $payment['last_payment_date']; ?>
                                </td>
                                <td><?php echo $payment['mode_of_payment']; ?></td>
                                <td>
                                    <span class="status-completed">
                                        <i class="fas fa-check-circle"></i> <?php echo ucfirst($payment['payment_status']); ?>
                                    </span>
                                </td>
                                <td>
                                    <a href="<?php echo base_url('users/payment_invoice/' . (int) $payment['id']); ?>" class="btn btn-sm btn-outline-primary">
                                        <i class="fas fa-file-download"></i> Invoice
                                    </a>
                                </td>
                            </tr>
                        <?php endforeach; ?>
                    <?php endif; ?>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php
start_js();
?>
<script>
$(document).ready(function () {
    // Initialize the DataTable
    $('#projectsTable').DataTable();

    // Format payment date and last payment date using Moment.js
    $('.payment-date').each(function () {
        var date = $(this).text().trim();
        if (date) {
            var formattedDate = moment(date).format('DD MMM YYYY');
            $(this).text(formattedDate);
        }
    });

    $('.last-payment-date').each(function () {
        var date = $(this).text().trim();
        if (date) {
            var formattedDate = moment(date).format('DD MMM YYYY, hh:mm A');
            $(this).text(formattedDate);
        }
    });
});
</script>
<?php
end_js();
?>
