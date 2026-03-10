<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo isset($title) ? $title : 'Order Downloads'; ?></title>

    <?php $this->load->view('admin/adminheadertop') ?>

    <!-- Custom fonts and styles -->
    <link href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i" rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <style>
        .download-card {
            border: 1px solid #e3e6f0;
            border-radius: 0.35rem;
            margin-bottom: 1rem;
            transition: all 0.3s;
        }
        .download-card:hover {
            box-shadow: 0 0.15rem 1.75rem 0 rgba(58, 59, 69, 0.15);
        }
        .file-icon {
            font-size: 2rem;
            color: #5a5c69;
            text-align: center;
        }
        .order-info {
            background: #f8f9fc;
            border-radius: 0.35rem;
            padding: 1.5rem;
            margin-bottom: 2rem;
        }
        .status-badge {
            font-size: 0.875rem;
        }
    </style>
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">Order Downloads</h1>
                        <div>
                            <a href="<?php echo base_url('admin/view_store_invoice/' . $order['id']); ?>" 
                               target="_blank" class="d-none d-sm-inline-block btn btn-sm btn-success shadow-sm mr-2">
                                <i class="fas fa-file-invoice fa-sm text-white-50"></i> View Invoice
                            </a>
                            <a href="<?php echo base_url('admin/store_orders'); ?>" 
                               class="d-none d-sm-inline-block btn btn-sm btn-secondary shadow-sm">
                                <i class="fas fa-arrow-left fa-sm text-white-50"></i> Back to Orders
                            </a>
                        </div>
                    </div>

                    <!-- Order Information -->
                    <div class="order-info">
                        <div class="row">
                            <div class="col-md-6">
                                <h5 class="text-primary mb-3">Order Information</h5>
                                <p><strong>Order Number:</strong> <?= htmlspecialchars($order['order_number']) ?></p>
                                <p><strong>Order Date:</strong> <?= date('F j, Y, g:i a', strtotime($order['created_at'])) ?></p>
                                <p><strong>Payment Status:</strong> 
                                    <span class="badge badge-<?= $order['payment_status'] == 'completed' ? 'success' : ($order['payment_status'] == 'pending' ? 'warning' : 'danger') ?>">
                                        <?= ucfirst($order['payment_status']) ?>
                                    </span>
                                </p>
                                <p><strong>Total Amount:</strong> ₹<?= number_format($order['price'] * 1.18, 2) ?> <small class="text-muted">(incl. 18% GST)</small></p>
                            </div>
                            <div class="col-md-6">
                                <h5 class="text-primary mb-3">Customer Information</h5>
                                <p><strong>Customer:</strong> <?= htmlspecialchars($order['first_name'] . ' ' . $order['last_name']) ?></p>
                                <p><strong>Email:</strong> <?= htmlspecialchars($order['email']) ?></p>
                                <p><strong>Product:</strong> <?= htmlspecialchars($order['product_title']) ?></p>
                                <?php if (!empty($order['download_expires_at'])): ?>
                                <p><strong>Download Expires:</strong> <?= date('F j, Y, g:i a', strtotime($order['download_expires_at'])) ?></p>
                                <?php endif; ?>
                            </div>
                        </div>
                    </div>

                    <!-- Product Files -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Product Files</h6>
                        </div>
                        <div class="card-body">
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
                                                        <i class="fas fa-file-archive text-primary"></i>
                                                    <?php endif; ?>
                                                </div>
                                            </div>
                                            <div class="col-md-7">
                                                <h5 class="mb-1">
                                                    <?= htmlspecialchars($file['original_name']) ?>
                                                    <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url'): ?>
                                                        <small class="badge badge-info ml-2">External Link</small>
                                                    <?php endif; ?>
                                                </h5>
                                                <p class="text-muted mb-1">
                                                    <?= ucfirst(str_replace('_', ' ', $file['file_type'])) ?> •
                                                    <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url'): ?>
                                                        External File
                                                    <?php else: ?>
                                                        <?= isset($file['file_size']) && $file['file_size'] ? number_format($file['file_size'] / 1024 / 1024, 2) . ' MB' : 'Size unknown' ?>
                                                    <?php endif; ?>
                                                </p>
                                                <?php if (isset($file['storage_type']) && $file['storage_type'] === 'url' && !empty($file['external_url'])): ?>
                                                    <small class="text-info">
                                                        <i class="fas fa-external-link-alt"></i>
                                                        <?= htmlspecialchars(parse_url($file['external_url'], PHP_URL_HOST)) ?>
                                                    </small><br>
                                                <?php endif; ?>
                                                <small class="text-muted">
                                                    Added on <?= date('M j, Y', strtotime($file['created_at'])) ?>
                                                </small>
                                            </div>
                                            <div class="col-md-4 text-right">
                                                <?php if ($order['payment_status'] == 'completed'): ?>
                                                    <?php if (!$order['download_expires_at'] || strtotime($order['download_expires_at']) > time()): ?>
                                                        <a href="<?= base_url('admin/download_file/' . $order['id'] . '/' . $file['id']) ?>"
                                                           class="btn btn-primary">
                                                            <i class="fas fa-download"></i> Download
                                                        </a>
                                                    <?php else: ?>
                                                        <button class="btn btn-secondary" disabled>
                                                            <i class="fas fa-lock"></i> Expired
                                                        </button>
                                                    <?php endif; ?>
                                                <?php else: ?>
                                                    <button class="btn btn-warning" disabled>
                                                        <i class="fas fa-clock"></i> Payment Pending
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
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Download History</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>File</th>
                                            <th>Downloaded At</th>
                                            <th>IP Address</th>
                                            <th>User Agent</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php foreach ($download_history as $download): ?>
                                        <tr>
                                            <td><?= htmlspecialchars($download['file_name'] ?? 'Unknown') ?></td>
                                            <td><?= date('M j, Y g:i A', strtotime($download['downloaded_at'])) ?></td>
                                            <td><?= htmlspecialchars($download['ip_address']) ?></td>
                                            <td><?= htmlspecialchars(substr($download['user_agent'], 0, 50)) ?>...</td>
                                        </tr>
                                        <?php endforeach; ?>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                    <?php endif; ?>

                </div>
            </div>

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>

    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>

    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <!-- JavaScript for Notifications -->
    <?php $this->load->view('admin/script'); ?>

</body>

</html>
