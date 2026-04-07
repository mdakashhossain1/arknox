<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Store Orders</h1>
            <p class="text-base-content/60 text-sm mt-0.5">View and manage all digital store orders</p>
        </div>
        <a href="<?php echo base_url('admin/store_products'); ?>" class="btn btn-sm btn-ghost gap-2">
            <i class="fas fa-arrow-left fa-sm"></i> Back to Products
        </a>
    </div>

    <!-- Stats Cards -->
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4 mb-6">
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-orange-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-shopping-cart text-orange-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Total Orders</div>
                <div class="text-2xl font-bold text-base-content"><?php echo isset($orders) ? count($orders) : 0; ?></div>
            </div>
        </div>

        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-green-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-check-circle text-green-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Completed Orders</div>
                <div class="text-2xl font-bold text-base-content">
                    <?php echo isset($orders) ? count(array_filter($orders, function($o) { return $o['payment_status'] == 'completed'; })) : 0; ?>
                </div>
            </div>
        </div>

        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-yellow-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-clock text-yellow-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Pending Orders</div>
                <div class="text-2xl font-bold text-base-content">
                    <?php echo isset($orders) ? count(array_filter($orders, function($o) { return $o['payment_status'] == 'pending'; })) : 0; ?>
                </div>
            </div>
        </div>

        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-cyan-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-rupee-sign text-cyan-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Total Revenue</div>
                <div class="text-2xl font-bold text-base-content">
                    ₹<?php
                        if (isset($orders)) {
                            $completed_orders = array_filter($orders, function($o) { return $o['payment_status'] == 'completed'; });
                            $total_revenue = 0;
                            foreach ($completed_orders as $order) {
                                $base_amount = $order['price'];
                                $total_with_gst = $base_amount * 1.18;
                                $total_revenue += $total_with_gst;
                            }
                            echo number_format($total_revenue, 2);
                        } else {
                            echo '0.00';
                        }
                    ?>
                </div>
            </div>
        </div>
    </div>

    <!-- Orders Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center justify-between">
            <h2 class="font-semibold text-base-content m-0">All Orders</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="dataTable" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>Order #</th>
                        <th>Customer</th>
                        <th>Product</th>
                        <th>Amount</th>
                        <th>Payment Status</th>
                        <th>Order Status</th>
                        <th>Date</th>
                        <th>Actions</th>
                    </tr>
                </thead>
                <tbody>
                    <?php if (!empty($orders)): ?>
                        <?php foreach ($orders as $order): ?>
                            <tr>
                                <td class="font-semibold text-base-content"><?php echo htmlspecialchars($order['order_number']); ?></td>
                                <td>
                                    <div>
                                        <span class="font-semibold text-base-content"><?php echo htmlspecialchars($order['customer_name']); ?></span><br>
                                        <small class="text-base-content/50"><?php echo htmlspecialchars($order['customer_email']); ?></small>
                                    </div>
                                </td>
                                <td>
                                    <div>
                                        <span class="font-semibold text-base-content"><?php echo character_limiter(htmlspecialchars($order['product_title']), 40); ?></span><br>
                                        <small class="text-base-content/50"><?php echo htmlspecialchars($order['category_name']); ?></small>
                                    </div>
                                </td>
                                <td class="font-semibold text-base-content">
                                    ₹<?php
                                        $base_amount = $order['price'];
                                        $total_with_gst = $base_amount * 1.18;
                                        echo number_format($total_with_gst, 2);
                                    ?>
                                </td>
                                <td>
                                    <?php if ($order['payment_status'] == 'completed'): ?>
                                        <span class="badge badge-success badge-sm">Completed</span>
                                    <?php elseif ($order['payment_status'] == 'pending'): ?>
                                        <span class="badge badge-warning badge-sm">Pending</span>
                                    <?php elseif ($order['payment_status'] == 'failed'): ?>
                                        <span class="badge badge-error badge-sm">Failed</span>
                                    <?php else: ?>
                                        <span class="badge badge-ghost badge-sm"><?php echo ucfirst($order['payment_status']); ?></span>
                                    <?php endif; ?>
                                </td>
                                <td>
                                    <?php if ($order['order_status'] == 'completed'): ?>
                                        <span class="badge badge-success badge-sm">Completed</span>
                                    <?php elseif ($order['order_status'] == 'processing'): ?>
                                        <span class="badge badge-info badge-sm">Processing</span>
                                    <?php elseif ($order['order_status'] == 'cancelled'): ?>
                                        <span class="badge badge-error badge-sm">Cancelled</span>
                                    <?php else: ?>
                                        <span class="badge badge-ghost badge-sm"><?php echo ucfirst($order['order_status']); ?></span>
                                    <?php endif; ?>
                                </td>
                                <td class="text-sm"><?php echo date('M d, Y g:i A', strtotime($order['created_at'])); ?></td>
                                <td>
                                    <div class="flex items-center gap-2">
                                        <a href="<?php echo base_url('admin/view_order/' . $order['id']); ?>"
                                           class="text-blue-400 hover:text-blue-600 transition-colors"
                                           title="View Details">
                                            <i class="fas fa-eye"></i>
                                        </a>
                                        <?php if ($order['payment_status'] == 'completed'): ?>
                                            <a href="<?php echo base_url('admin/view_order_downloads/' . $order['id']); ?>"
                                               target="_blank"
                                               class="text-green-400 hover:text-green-600 transition-colors"
                                               title="View Downloads">
                                                <i class="fas fa-download"></i>
                                            </a>
                                        <?php endif; ?>
                                    </div>
                                </td>
                            </tr>
                        <?php endforeach; ?>
                    <?php endif; ?>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function () {
    $('#dataTable').DataTable({
        "order": [[6, "desc"]],
        "pageLength": 25,
        "columnDefs": [
            { "orderable": false, "targets": [7] }
        ]
    });
});
</script>
<?php end_js(); ?>
