<!-- Profile Header -->
<div class="card border-0 shadow-sm mb-4" style="background: linear-gradient(135deg, #F25C05 0%, #e04e02 100%);">
    <div class="card-body text-white p-4">
        <div class="row align-items-center">
            <div class="col-md-3 text-center">
                <?php if (!empty($user['profile_picture']) && file_exists('./uploads/profile_pictures/' . $user['profile_picture'])): ?>
                    <img src="<?= base_url('uploads/profile_pictures/' . $user['profile_picture']) ?>"
                         alt="Profile Picture" class="rounded-circle border border-4 border-white shadow"
                         style="width: 120px; height: 120px; object-fit: cover;">
                <?php else: ?>
                    <div class="rounded-circle border border-4 border-white bg-light text-dark d-inline-flex align-items-center justify-content-center shadow"
                         style="width: 120px; height: 120px;">
                        <i class="fas fa-user fa-3x"></i>
                    </div>
                <?php endif; ?>
            </div>
            <div class="col-md-6">
                <h1 class="mb-2 h3"><?= htmlspecialchars(($user['first_name'] ?? '') . ' ' . ($user['last_name'] ?? '')) ?></h1>
                <p class="mb-1"><i class="fas fa-envelope me-2"></i><?= htmlspecialchars($user['email'] ?? 'N/A') ?></p>
                <?php if (!empty($user['phone'])): ?>
                    <p class="mb-1"><i class="fas fa-phone me-2"></i><?= htmlspecialchars($user['phone']) ?></p>
                <?php endif; ?>
                <p class="mb-0"><i class="fas fa-calendar me-2"></i>Member since <?= $user['created_at'] ? date('M Y', strtotime($user['created_at'])) : 'N/A' ?></p>
            </div>
            <div class="col-md-3 text-md-end">
                <a href="<?= base_url('users/general_setting') ?>" class="btn btn-icon-only" title="Edit Profile">
                    <i class="fas fa-edit fa-lg"></i>
                </a>
                <a href="<?= base_url('users/profile_picture_update') ?>" class="btn btn-icon-only" title="Update Photo">
                    <i class="fas fa-camera fa-lg"></i>
                </a>
            </div>
        </div>
    </div>
</div>

<!-- Profile Completion -->
<?php if (!$profile_completion['is_complete']): ?>
<div class="card border-0 shadow-sm mb-4">
    <div class="card-body">
        <h6 class="card-title text-warning">
            <i class="fas fa-exclamation-triangle me-2"></i>Complete Your Profile
        </h6>
        <div class="progress mb-3" style="height: 10px;">
            <div class="progress-bar bg-primary" role="progressbar"
                 style="width: <?= $profile_completion['completion_percentage'] ?>%; background: linear-gradient(90deg, #F25C05, #e04e02) !important;"
                 aria-valuenow="<?= $profile_completion['completion_percentage'] ?>"
                 aria-valuemin="0" aria-valuemax="100"></div>
        </div>
        <p class="small text-muted mb-2"><?= $profile_completion['completion_percentage'] ?>% Complete</p>
        <a href="<?= base_url('users/general_setting') ?>" class="btn btn-icon-only btn-warning" title="Complete Profile">
            <i class="fas fa-arrow-right fa-lg"></i>
        </a>
    </div>
</div>
<?php endif; ?>

<!-- Statistics Cards -->
<div class="row mb-4">
    <div class="col-md-3 mb-3">
        <div class="card border-0 shadow-sm text-center h-100">
            <div class="card-body p-4">
                <div class="display-4 fw-bold mb-2" style="color: #F25C05;"><?= $purchase_stats['total_orders'] ?? 0 ?></div>
                <div class="text-muted">Total Orders</div>
            </div>
        </div>
    </div>
    <div class="col-md-3 mb-3">
        <div class="card border-0 shadow-sm text-center h-100">
            <div class="card-body p-4">
                <div class="display-4 fw-bold mb-2" style="color: #F25C05;">₹<?= number_format($purchase_stats['total_spent'] ?? 0, 0) ?></div>
                <div class="text-muted">Total Spent</div>
            </div>
        </div>
    </div>
    <div class="col-md-3 mb-3">
        <div class="card border-0 shadow-sm text-center h-100">
            <div class="card-body p-4">
                <div class="display-4 fw-bold mb-2" style="color: #F25C05;"><?= isset($download_history) ? count($download_history) : 0 ?></div>
                <div class="text-muted">Downloads</div>
            </div>
        </div>
    </div>
    <div class="col-md-3 mb-3">
        <div class="card border-0 shadow-sm text-center h-100">
            <div class="card-body p-4">
                <div class="h4 fw-bold mb-2 text-truncate" style="color: #F25C05;"><?= $purchase_stats['favorite_category'] ?? 'N/A' ?></div>
                <div class="text-muted">Favorite Category</div>
            </div>
        </div>
    </div>
</div>

<!-- My Products Table -->
<div class="card border-0 shadow-sm mb-4">
    <div class="card-header bg-white border-bottom">
        <h5 class="mb-0"><i class="fas fa-shopping-bag me-2"></i>My Products</h5>
    </div>
    <div class="card-body">
        <?php if (!empty($purchased_products)): ?>
            <div class="table-responsive">
                <table id="productsTable" class="table table-bordered table-striped table-hover">
                    <thead>
                        <tr>
                            <th>Product</th>
                            <th>Purchase Date</th>
                            <th>Amount</th>
                            <th>Status</th>
                            <th>Actions</th>
                        </tr>
                    </thead>
                    <tbody>
                        <?php foreach ($purchased_products as $order): ?>
                        <tr>
                            <td><?= htmlspecialchars($order['product_title'] ?? 'N/A') ?></td>
                            <td><?= $order['created_at'] ? date('M j, Y', strtotime($order['created_at'])) : 'N/A' ?></td>
                            <td class="text-success fw-bold">₹<?= number_format($order['total_amount'] ?? 0, 2) ?></td>
                            <td>
                                <span class="badge <?= ($order['order_status'] ?? 'pending') == 'completed' ? 'bg-success' : 'bg-warning' ?>">
                                    <?= ucfirst($order['order_status'] ?? 'pending') ?>
                                </span>
                            </td>
                            <td>
                                <?php if (($order['payment_status'] ?? '') == 'completed'): ?>
                                    <a href="<?= base_url('users/download-product/' . $order['id']) ?>"
                                       class="btn btn-sm btn-primary" style="background-color: #F25C05; border-color: #F25C05;">
                                        <i class="fas fa-download"></i> Download
                                    </a>
                                <?php else: ?>
                                    <span class="badge bg-warning">Processing</span>
                                <?php endif; ?>
                            </td>
                        </tr>
                        <?php endforeach; ?>
                    </tbody>
                </table>
            </div>
        <?php else: ?>
            <div class="text-center py-5">
                <i class="fas fa-shopping-bag text-muted mb-3" style="font-size: 4rem; opacity: 0.3;"></i>
                <h3 class="text-muted">No Products Purchased Yet</h3>
                <p class="text-muted">You haven't purchased any products from our store yet.</p>
                <a href="<?= base_url('store') ?>" class="btn btn-primary btn-lg" style="background-color: #F25C05; border-color: #F25C05;">
                    <i class="fas fa-shopping-cart"></i> Browse Store
                </a>
            </div>
        <?php endif; ?>
    </div>
</div>

<!-- Recent Activity Table -->
<div class="card border-0 shadow-sm mb-4">
    <div class="card-header bg-white border-bottom">
        <h5 class="mb-0"><i class="fas fa-history me-2"></i>Recent Activity</h5>
    </div>
    <div class="card-body">
        <?php if (!empty($recent_activity)): ?>
            <div class="table-responsive">
                <table id="activityTable" class="table table-bordered table-striped table-hover">
                    <thead>
                        <tr>
                            <th>Activity</th>
                            <th>Date & Time</th>
                            <th>Status</th>
                        </tr>
                    </thead>
                    <tbody>
                        <?php foreach ($recent_activity as $activity): ?>
                        <tr>
                            <td>
                                <i class="<?= $activity['icon'] ?? 'fas fa-circle' ?> me-2" style="color: #F25C05;"></i>
                                <?= htmlspecialchars($activity['title'] ?? 'N/A') ?>
                            </td>
                            <td><?= $activity['date'] ? date('M j, Y g:i A', strtotime($activity['date'])) : 'N/A' ?></td>
                            <td>
                                <span class="badge bg-<?= ($activity['status'] ?? 'pending') == 'completed' ? 'success' : 'warning' ?>">
                                    <?= ucfirst($activity['status'] ?? 'pending') ?>
                                </span>
                            </td>
                        </tr>
                        <?php endforeach; ?>
                    </tbody>
                </table>
            </div>
        <?php else: ?>
            <div class="text-center py-5">
                <i class="fas fa-history text-muted mb-3" style="font-size: 4rem; opacity: 0.3;"></i>
                <h3 class="text-muted">No Recent Activity</h3>
                <p class="text-muted">Your recent activity will appear here.</p>
            </div>
        <?php endif; ?>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    // Initialize DataTables for Products
    $('#productsTable').DataTable({
        responsive: true,
        order: [[1, 'desc']], // Sort by Purchase Date descending
        pageLength: 10,
        language: {
            search: "Search products:",
            lengthMenu: "Show _MENU_ products per page",
            info: "Showing _START_ to _END_ of _TOTAL_ products",
            infoEmpty: "No products found",
            infoFiltered: "(filtered from _MAX_ total products)"
        },
        columnDefs: [
            { orderable: false, targets: 4 } // Disable sorting on Actions column
        ]
    });

    // Initialize DataTables for Activity
    $('#activityTable').DataTable({
        responsive: true,
        order: [[1, 'desc']], // Sort by Date descending
        pageLength: 10,
        language: {
            search: "Search activity:",
            lengthMenu: "Show _MENU_ activities per page",
            info: "Showing _START_ to _END_ of _TOTAL_ activities",
            infoEmpty: "No activities found",
            infoFiltered: "(filtered from _MAX_ total activities)"
        }
    });

    // Initialize tooltips
    $('[data-bs-toggle="tooltip"]').tooltip();
});
</script>
<?php end_js(); ?>
