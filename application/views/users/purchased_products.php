
<!-- Page Header -->
<div class="d-sm-flex align-items-center justify-content-between mb-4">
    <h1 class="h3 mb-0 text-gray-800">My Purchased Products</h1>
    <a href="<?= base_url('store') ?>" class="btn btn-sm btn-primary shadow-sm">
        <i class="fas fa-shopping-cart fa-sm text-white-50"></i> Browse Store
    </a>
</div>

<?php if (!empty($purchased_products)): ?>

    <!-- Purchase Summary Cards -->
    <div class="row mb-4">
        <div class="col-xl-3 col-md-6 mb-3">
            <div class="card text-center border-0 shadow-sm bg-light">
                <div class="card-body p-4">
                    <h3 class="text-primary fw-bold mb-1"><?= count($purchased_products) ?></h3>
                    <p class="text-muted small mb-0">Total Products</p>
                </div>
            </div>
        </div>
        <div class="col-xl-3 col-md-6 mb-3">
            <div class="card text-center border-0 shadow-sm bg-light">
                <div class="card-body p-4">
                    <h3 class="text-success fw-bold mb-1">
                        ₹<?= number_format(array_sum(array_column($purchased_products, 'total_amount')), 2) ?>
                    </h3>
                    <p class="text-muted small mb-0">Total Spent</p>
                </div>
            </div>
        </div>
        <div class="col-xl-3 col-md-6 mb-3">
            <div class="card text-center border-0 shadow-sm bg-light">
                <div class="card-body p-4">
                    <h3 class="text-info fw-bold mb-1">
                        <?= count(array_filter($purchased_products, function($p) { return $p['payment_status'] == 'completed'; })) ?>
                    </h3>
                    <p class="text-muted small mb-0">Completed Orders</p>
                </div>
            </div>
        </div>
        <div class="col-xl-3 col-md-6 mb-3">
            <div class="card text-center border-0 shadow-sm bg-light">
                <div class="card-body p-4">
                    <h3 class="text-warning fw-bold mb-1">
                        <?= count(array_filter($purchased_products, function($p) { return $p['payment_status'] != 'completed'; })) ?>
                    </h3>
                    <p class="text-muted small mb-0">Pending Orders</p>
                </div>
            </div>
        </div>
    </div>

    <!-- Order Details Table -->
    <div class="card shadow mb-4 mt-4">
        <div class="card-header py-3">
            <h6 class="m-0 font-weight-bold text-primary">Order Details</h6>
        </div>
        <div class="card-body">
            <div class="table-responsive">
                <table id="purchasedProductsTable" class="table table-bordered table-hover">
                    <thead>
                        <tr>
                            <th>Order #</th>
                            <th>Product</th>
                            <th>Purchase Date</th>
                            <th>Amount</th>
                            <th>Payment Status</th>
                            <th>Order Status</th>
                            <th>Action</th>
                        </tr>
                    </thead>
                    <tbody>
                        <?php foreach ($purchased_products as $order): ?>
                        <tr>
                            <td><?= htmlspecialchars($order['order_number'] ?? 'N/A') ?></td>
                            <td><?= htmlspecialchars($order['product_title'] ?? 'N/A') ?></td>
                            <td><?= $order['created_at'] ? date('M j, Y', strtotime($order['created_at'])) : 'N/A' ?></td>
                            <td>₹<?= number_format($order['total_amount'] ?? 0, 2) ?></td>
                            <td>
                                <span class="badge bg-<?= ($order['payment_status'] ?? 'pending') == 'completed' ? 'success' : 'warning' ?>">
                                    <?= ucfirst($order['payment_status'] ?? 'pending') ?>
                                </span>
                            </td>
                            <td>
                                <span class="badge bg-<?= ($order['order_status'] ?? 'pending') == 'completed' ? 'success' : 'info' ?>">
                                    <?= ucfirst($order['order_status'] ?? 'pending') ?>
                                </span>
                            </td>
                            <td>
                                <?php if (($order['payment_status'] ?? '') == 'completed'): ?>
                                    <a href="<?= base_url('users/download-product/' . $order['id']) ?>"
                                       class="btn btn-sm btn-primary">
                                        <i class="fas fa-download"></i> Download
                                    </a>
                                <?php else: ?>
                                    <span class="text-muted">Processing</span>
                                <?php endif; ?>
                            </td>
                        </tr>
                        <?php endforeach; ?>
                    </tbody>
                </table>
            </div>
        </div>
    </div>

<?php else: ?>
    <div class="text-center py-5">
        <i class="fas fa-shopping-bag fa-4x text-muted mb-4"></i>
        <h3 class="text-dark mb-3">No Products Purchased Yet</h3>
        <p class="text-muted mb-4">You haven't purchased any products from our store yet.</p>
        <a href="<?= base_url('store') ?>" class="btn btn-primary btn-lg rounded-pill shadow">
            <i class="fas fa-shopping-cart me-2"></i> Browse Store
        </a>
    </div>
<?php endif; ?>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    // Initialize DataTables
    $('#purchasedProductsTable').DataTable({
        responsive: true,
        order: [[2, 'desc']], // Sort by Purchase Date descending
        pageLength: 10,
        language: {
            search: "Search orders:",
            lengthMenu: "Show _MENU_ orders per page",
            info: "Showing _START_ to _END_ of _TOTAL_ orders",
            infoEmpty: "No orders found",
            infoFiltered: "(filtered from _MAX_ total orders)"
        },
        columnDefs: [
            { orderable: false, targets: 6 } // Disable sorting on Action column
        ]
    });
});
</script>
<?php end_js(); ?>
