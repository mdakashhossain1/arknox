<?php
start_css();
?>
<style>
.status-pending {
    background-color: #f1c40f;
    color: #fff;
    padding: 5px 10px;
    border-radius: 12px;
    display: inline-block;
}
</style>
<?php
end_css();
?>

<h1 class="h3 mb-2 text-gray-800">Pending payments</h1>
<p class="mb-4">List of your Pending payments of your current project.</p>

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

    <!-- Total Pending Amount Card -->
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card border-left-danger shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-danger text-uppercase mb-1">
                            Total Pending Amount</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            ₹<?php echo isset($total_payment_amount_pending) ? number_format($total_payment_amount_pending, 2) : '0.00'; ?>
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
        <h6 class="m-0 font-weight-bold text-primary">Pending payments</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="projectsTable" class="table table-bordered" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Project Order ID</th>
                        <th>Project name</th>
                        <th>Amount</th>
                        <th>Payment Date</th>
                        <th>Last Payment Date</th>
                        <th>Mode of Payment</th>
                        <th>Status</th>
                        <th>Action</th>
                    </tr>
                </thead>
                <tbody>
                    <?php if (!empty($payments)): ?>
                        <?php foreach ($payments as $payment): ?>
                            <tr>
                                <td><?php echo $payment['id']; ?></td>
                                <td><?php echo $payment['project_order_id']; ?></td>
                                <td><?php echo $payment['project_name'] ?></td>
                                <td><?php echo $payment['amount']; ?></td>
                                <td class="payment-date"><?php echo $payment['payment_date']; ?></td>
                                <td class="last-payment-date"><?php echo $payment['last_payment_date']; ?>
                                </td>
                                <td><?php echo $payment['mode_of_payment']; ?></td>
                                <td>
                                    <?php if ($payment['payment_status'] == 'pending'): ?>
                                        <span
                                            class="status-pending"><?php echo ucfirst($payment['payment_status']); ?></span>
                                    <?php else: ?>
                                        <?php echo ucfirst($payment['payment_status']); ?>
                                    <?php endif; ?>
                                </td>
                                <td>
                                    <?php if ($payment['payment_status'] == 'pending'): ?>
                                        <div class="d-flex flex-column align-items-stretch gap-2">
                                            <button
                                                class="btn btn-outline-primary btn-sm rounded-pill pay-now-btn"
                                                data-id="<?php echo $payment['id']; ?>">
                                                Pay Now
                                            </button>

                                            <!-- Divider -->
                                            <div class="text-center">
                                                <span class="text-muted small">or</span>
                                            </div>

                                            <button
                                                class="btn btn-outline-secondary btn-sm rounded-pill pay-offline-btn"
                                                data-id="<?php echo $payment['id']; ?>">
                                                Pay Offline
                                            </button>
                                        </div>
                                    <?php else: ?>
                                        <span class="text-muted">N/A</span>
                                    <?php endif; ?>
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
<script src="https://checkout.razorpay.com/v1/checkout.js"></script>
<script>
$(document).ready(function () {
    // Initialize the DataTable
    $('#projectsTable').DataTable();

    // Set relative time format with Moment.js
    moment.updateLocale('en', {
        relativeTime: {
            future: 'in %s',
            past: '%s',
            s: 'a few seconds left',
            ss: '%d sec left',
            m: '1 min left',
            mm: '%d min left',
            h: '1 hour left',
            hh: '%d hours left',
            d: '1 day left',
            dd: '%d days left',
            M: '1 month left',
            MM: '%d months left',
            y: '1 year left',
            yy: '%d years left'
        }
    });

    // Format payment date and last payment date using relative time
    $('.payment-date').each(function () {
        var date = $(this).text().trim();
        var formattedDate = moment(date).fromNow();
        $(this).text(formattedDate);
    });

    $('.last-payment-date').each(function () {
        var date = $(this).text().trim();
        var formattedDate = moment(date).fromNow();
        $(this).text(formattedDate);
    });

    // Pay Now button handler
    $(document).on('click', '.pay-now-btn', function () {
        var paymentId = $(this).data('id');

        showConfirm(
            'Are you sure?',
            'Do you want to proceed with the payment?',
            function() {
                window.location.href = base_url + 'payment/online_payment/' + paymentId;
            }
        );
    });

    // Pay Offline button handler
    $(document).on('click', '.pay-offline-btn', function () {
        var paymentId = $(this).data('id');

        Swal.fire({
            title: 'Pay Offline',
            text: 'Do you want to proceed with offline payment?',
            icon: 'info',
            showCancelButton: true,
            confirmButtonText: 'Yes, Confirm!',
            cancelButtonText: 'Cancel',
            confirmButtonColor: '#F25C05'
        }).then((result) => {
            if (result.isConfirmed) {
                window.location.href = base_url + 'payment/offline_payment/' + paymentId;
            }
        });
    });
});
</script>
<?php
end_js();
?>
