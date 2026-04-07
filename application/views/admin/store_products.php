<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Store Products</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Manage digital products available in the store</p>
        </div>
        <a href="<?php echo base_url('admin/add_store_product'); ?>" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 gap-2">
            <i class="fas fa-plus fa-sm"></i> Add New Product
        </a>
    </div>

    <!-- Stats Cards -->
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4 mb-6">
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-orange-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-box text-orange-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Total Products</div>
                <div class="text-2xl font-bold text-base-content"><?php echo isset($products) ? count($products) : 0; ?></div>
            </div>
        </div>

        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-green-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-check-circle text-green-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Active Products</div>
                <div class="text-2xl font-bold text-base-content">
                    <?php echo isset($products) ? count(array_filter($products, function($p) { return $p['status'] == 'active'; })) : 0; ?>
                </div>
            </div>
        </div>

        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-yellow-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-star text-yellow-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Featured Products</div>
                <div class="text-2xl font-bold text-base-content">
                    <?php echo isset($products) ? count(array_filter($products, function($p) { return $p['featured'] == 1; })) : 0; ?>
                </div>
            </div>
        </div>

        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-5 flex items-center gap-4">
            <div class="w-12 h-12 rounded-lg bg-cyan-100 flex items-center justify-center flex-shrink-0">
                <i class="fas fa-download text-cyan-600 text-lg"></i>
            </div>
            <div>
                <div class="text-xs font-semibold uppercase tracking-wide text-base-content/50">Total Downloads</div>
                <div class="text-2xl font-bold text-base-content">
                    <?php echo isset($products) ? array_sum(array_column($products, 'downloads_count')) : 0; ?>
                </div>
            </div>
        </div>
    </div>

    <!-- Products Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center justify-between">
            <h2 class="font-semibold text-base-content m-0">All Store Products</h2>
            <a href="<?php echo base_url('admin/store_categories'); ?>" class="btn btn-sm btn-ghost gap-2 text-xs">
                <i class="fas fa-tags"></i> Manage Categories
            </a>
        </div>
        <div class="p-4 overflow-x-auto">
            <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="dataTable" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>Image</th>
                        <th>Product</th>
                        <th>Category</th>
                        <th>Price</th>
                        <th>Status</th>
                        <th>Downloads</th>
                        <th>Created</th>
                        <th>Actions</th>
                    </tr>
                </thead>
                <tbody>
                    <?php if (!empty($products)): ?>
                        <?php foreach ($products as $product): ?>
                            <tr>
                                <td>
                                    <?php if ($product['featured_image']): ?>
                                        <img src="<?php echo base_url('uploads/store/products/' . $product['featured_image']); ?>"
                                             alt="<?php echo htmlspecialchars($product['title']); ?>"
                                             class="rounded object-cover" style="width:60px;height:40px;object-fit:cover;">
                                    <?php else: ?>
                                        <div class="bg-base-200 rounded flex items-center justify-center" style="width:60px;height:40px;">
                                            <i class="fas fa-image text-base-content/30"></i>
                                        </div>
                                    <?php endif; ?>
                                </td>
                                <td>
                                    <div>
                                        <span class="font-semibold text-base-content"><?php echo character_limiter(htmlspecialchars($product['title']), 50); ?></span>
                                        <?php if ($product['featured']): ?>
                                            <span class="badge badge-warning badge-sm ml-1">Featured</span>
                                        <?php endif; ?>
                                        <br>
                                        <small class="text-base-content/50"><?php echo character_limiter(strip_tags($product['short_description']), 80); ?></small>
                                    </div>
                                </td>
                                <td>
                                    <?php if ($product['category_name']): ?>
                                        <span class="badge badge-info badge-sm"><?php echo htmlspecialchars($product['category_name']); ?></span>
                                    <?php else: ?>
                                        <span class="text-base-content/40 text-xs">Uncategorized</span>
                                    <?php endif; ?>
                                </td>
                                <td>
                                    <?php if ($product['discount_price']): ?>
                                        <span class="text-success font-semibold">₹<?php echo number_format($product['discount_price'], 2); ?></span><br>
                                        <small class="text-base-content/40 line-through">₹<?php echo number_format($product['price'], 2); ?></small>
                                    <?php else: ?>
                                        <span class="text-success font-semibold">₹<?php echo number_format($product['price'], 2); ?></span>
                                    <?php endif; ?>
                                </td>
                                <td>
                                    <?php if ($product['status'] == 'active'): ?>
                                        <span class="badge badge-success badge-sm">Active</span>
                                    <?php elseif ($product['status'] == 'inactive'): ?>
                                        <span class="badge badge-error badge-sm">Inactive</span>
                                    <?php else: ?>
                                        <span class="badge badge-warning badge-sm">Draft</span>
                                    <?php endif; ?>
                                </td>
                                <td class="text-sm">
                                    <span class="flex items-center gap-1">
                                        <i class="fas fa-download text-base-content/30 text-xs"></i>
                                        <?php echo $product['downloads_count']; ?>
                                    </span>
                                </td>
                                <td class="text-sm"><?php echo date('M d, Y', strtotime($product['created_at'])); ?></td>
                                <td>
                                    <div class="flex items-center gap-2">
                                        <?php if ($product['status'] == 'active'): ?>
                                            <a href="<?php echo base_url('store/product/' . $product['slug']); ?>"
                                               target="_blank"
                                               class="text-blue-400 hover:text-blue-600 transition-colors"
                                               title="View Product">
                                                <i class="fas fa-eye"></i>
                                            </a>
                                        <?php endif; ?>
                                        <a href="<?php echo base_url('admin/edit_store_product/' . $product['id']); ?>"
                                           class="text-amber-400 hover:text-amber-600 transition-colors"
                                           title="Edit">
                                            <i class="fas fa-edit"></i>
                                        </a>
                                        <button
                                            hx-post="<?php echo base_url('admin/delete_store_product/' . $product['id']); ?>"
                                            hx-confirm="Are you sure you want to delete this product? This cannot be undone."
                                            hx-target="closest tr"
                                            hx-swap="outerHTML"
                                            class="text-red-400 hover:text-red-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                            title="Delete">
                                            <i class="fas fa-trash"></i>
                                        </button>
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
            { "orderable": false, "targets": [0, 7] }
        ]
    });
});
</script>
<?php end_js(); ?>
