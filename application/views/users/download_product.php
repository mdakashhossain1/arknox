<!-- Page Header -->
<div class="d-sm-flex align-items-center justify-content-between mb-4">
    <div>
        <h1 class="h3 mb-0 text-gray-800">Download Product</h1>
        <p class="mb-0 text-muted"><?= htmlspecialchars($order['product_title'] ?? 'N/A') ?></p>
    </div>
    <a href="<?= base_url('users/purchased-products') ?>" class="btn btn-sm btn-secondary shadow-sm">
        <i class="fas fa-arrow-left fa-sm"></i> Back to My Products
    </a>
</div>

<!-- Order Information -->
<div class="order-info">
    <div class="row">
        <div class="col-md-6">
            <h5>Order Details</h5>
            <p><strong>Order Number:</strong> <?= htmlspecialchars($order['order_number'] ?? 'N/A') ?></p>
            <p><strong>Purchase Date:</strong> <?= date('F j, Y, g:i a', strtotime($order['created_at'])) ?></p>
            <p><strong>Amount Paid:</strong> ₹<?= number_format($order['price'] * 1.18, 2) ?> <small class="text-muted">(incl. 18% GST)</small></p>
        </div>
        <div class="col-md-6">
            <h5>Product Information</h5>
            <p><strong>Product:</strong> <?= htmlspecialchars($order['product_title'] ?? 'N/A') ?></p>
            <p><strong>Payment Status:</strong>
                <span class="badge bg-success"><?= ucfirst($order['payment_status']) ?></span>
            </p>
            <p><strong>Order Status:</strong>
                <span class="badge bg-primary"><?= ucfirst($order['order_status']) ?></span>
            </p>
        </div>
    </div>
</div>

<!-- Access Information -->
<?php if ($order['download_expires_at']): ?>
    <?php if (strtotime($order['download_expires_at']) > time()): ?>
        <div class="access-info">
            <h6 class="text-success mb-2">
                <i class="fas fa-check-circle"></i> Download Access Active
            </h6>
            <p class="mb-0">
                Your download access is valid until <strong><?= date('F j, Y', strtotime($order['download_expires_at'])) ?></strong>
            </p>
        </div>
    <?php else: ?>
        <div class="warning-info">
            <h6 class="text-warning mb-2">
                <i class="fas fa-exclamation-triangle"></i> Download Access Expired
            </h6>
            <p class="mb-0">
                Your download access expired on <strong><?= date('F j, Y', strtotime($order['download_expires_at'])) ?></strong>.
                Please contact support for assistance.
            </p>
        </div>
    <?php endif; ?>
<?php endif; ?>

<!-- Download Files -->
<div class="row">
    <div class="col-12">
        <h4 class="mb-4">Available Downloads</h4>

        <?php if (!empty($product_files)): ?>
            <?php foreach ($product_files as $file): ?>
            <div class="card download-card">
                <div class="card-body">
                    <div class="row align-items-center">
                        <div class="col-md-1">
                            <div class="file-icon">
                                <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url'): ?>
                                    <i class="fas fa-link text-info"></i>
                                <?php else: ?>
                                    <i class="fas fa-file-archive text-white"></i>
                                <?php endif; ?>
                            </div>
                        </div>
                        <div class="col-md-7">
                            <h5 class="mb-1">
                                <?= htmlspecialchars($file['original_name'] ?? 'Unknown') ?>
                                <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url'): ?>
                                    <small class="badge bg-info ms-2">External Link</small>
                                <?php endif; ?>
                            </h5>
                            <p class="text-muted mb-1">
                                <?= ucfirst(str_replace('_', ' ', $file['file_type'] ?? 'file')) ?> •
                                <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url'): ?>
                                    External File
                                <?php else: ?>
                                    <?= isset($file['file_size']) && $file['file_size'] ? number_format($file['file_size'] / 1024 / 1024, 2) . ' MB' : 'Size unknown' ?>
                                <?php endif; ?>
                            </p>
                            <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url' && !empty($file['external_url'])): ?>
                                <small class="text-info">
                                    <i class="fas fa-external-link-alt"></i>
                                    <?= htmlspecialchars(parse_url($file['external_url'], PHP_URL_HOST) ?? '') ?>
                                </small><br>
                            <?php endif; ?>
                            <small class="text-muted">
                                Added on <?= date('M j, Y', strtotime($file['created_at'])) ?>
                            </small>
                        </div>
                        <div class="col-md-4 text-end">
                            <?php if (!$order['download_expires_at'] || strtotime($order['download_expires_at']) > time()): ?>
                                <a href="<?= base_url('store/download/' . $order['id'] . '/' . $file['id']) ?>"
                                   class="btn btn-primary">
                                    <i class="fas fa-download"></i> Download
                                </a>
                            <?php else: ?>
                                <button class="btn btn-secondary" disabled>
                                    <i class="fas fa-lock"></i> Expired
                                </button>
                            <?php endif; ?>
                        </div>
                    </div>
                </div>
            </div>
            <?php endforeach; ?>
        <?php else: ?>
            <div class="text-center py-5">
                <i class="fas fa-exclamation-circle fa-3x text-muted mb-3"></i>
                <h5>No Files Available</h5>
                <p class="text-muted">No downloadable files are currently available for this product.</p>
            </div>
        <?php endif; ?>
    </div>
</div>

<!-- Download History -->
<?php if (!empty($download_history)): ?>
<div class="card shadow mb-4 mt-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Download History</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="downloadHistoryTable" class="table table-bordered" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>File Name</th>
                        <th>Download Date</th>
                        <th>IP Address</th>
                    </tr>
                </thead>
                <tbody>
                    <?php foreach ($download_history as $download): ?>
                    <tr>
                        <td><?= htmlspecialchars($download['file_name'] ?? 'Unknown') ?></td>
                        <td><?= date('M j, Y g:i A', strtotime($download['downloaded_at'])) ?></td>
                        <td><?= htmlspecialchars($download['ip_address'] ?? 'N/A') ?></td>
                    </tr>
                    <?php endforeach; ?>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    $('#downloadHistoryTable').DataTable();
});
</script>
<?php end_js(); ?>
<?php endif; ?>

<!-- Important Notes -->
<div class="card shadow mb-4">
    <div class="card-body">
        <h5 class="card-title mb-3">
            <i class="fas fa-info-circle text-primary"></i> Important Notes
        </h5>
        <ul class="mb-0 ps-3">
            <li class="mb-2">You can download the files multiple times within the access period</li>
            <li class="mb-2">Keep your downloaded files safe as they contain your purchased source code</li>
            <li class="mb-2">If you encounter any issues with downloads, please contact our support team</li>
            <li class="mb-2">Make sure to extract and review the documentation included with your purchase</li>
            <li class="mb-0">For technical support regarding the source code, please refer to the included documentation</li>
        </ul>
    </div>
</div>

<!-- Support Section -->
<div class="text-center mb-4">
    <h6>Need Help?</h6>
    <p class="text-muted">If you're having trouble downloading or using your purchased product, we're here to help!</p>
    <a href="<?= base_url('contact') ?>" class="btn btn-outline-primary">
        <i class="fas fa-envelope"></i> Contact Support
    </a>
</div>
