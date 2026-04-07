<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Blog Posts</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Manage all blog posts and their publication status</p>
        </div>
        <a href="<?php echo base_url('admin/add_blog_post'); ?>" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 gap-2">
            <i class="fas fa-plus fa-sm"></i> Add New Post
        </a>
    </div>

    <!-- Posts Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center justify-between">
            <h2 class="font-semibold text-base-content m-0">All Blog Posts</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="dataTable" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>Featured Image</th>
                        <th>Title</th>
                        <th>Category</th>
                        <th>Author</th>
                        <th>Status</th>
                        <th>Views</th>
                        <th>Created</th>
                        <th>Actions</th>
                    </tr>
                </thead>
                <tbody>
                    <?php if (!empty($posts)): ?>
                        <?php foreach ($posts as $post): ?>
                            <tr>
                                <td>
                                    <?php if ($post['featured_image']): ?>
                                        <img src="<?php echo base_url('uploads/blog/' . $post['featured_image']); ?>"
                                             alt="<?php echo htmlspecialchars($post['title']); ?>"
                                             class="rounded object-cover" style="width:60px;height:40px;object-fit:cover;">
                                    <?php else: ?>
                                        <div class="bg-base-200 rounded flex items-center justify-center" style="width:60px;height:40px;">
                                            <i class="fas fa-image text-base-content/30"></i>
                                        </div>
                                    <?php endif; ?>
                                </td>
                                <td>
                                    <div>
                                        <span class="font-semibold text-base-content"><?php echo character_limiter(htmlspecialchars($post['title']), 50); ?></span>
                                        <br>
                                        <small class="text-base-content/50"><?php echo character_limiter(strip_tags($post['excerpt'] ?: $post['content']), 80); ?></small>
                                    </div>
                                </td>
                                <td>
                                    <?php if ($post['category_name']): ?>
                                        <span class="badge badge-info badge-sm"><?php echo htmlspecialchars($post['category_name']); ?></span>
                                    <?php else: ?>
                                        <span class="text-base-content/40 text-xs">Uncategorized</span>
                                    <?php endif; ?>
                                </td>
                                <td class="text-sm"><?php echo htmlspecialchars($post['author_name']); ?></td>
                                <td>
                                    <?php if ($post['status'] == 'published'): ?>
                                        <span class="badge badge-success badge-sm">Published</span>
                                    <?php else: ?>
                                        <span class="badge badge-warning badge-sm">Draft</span>
                                    <?php endif; ?>
                                </td>
                                <td class="text-sm">
                                    <span class="flex items-center gap-1">
                                        <i class="fas fa-eye text-base-content/30 text-xs"></i>
                                        <?php echo $post['views']; ?>
                                    </span>
                                </td>
                                <td class="text-sm"><?php echo date('M d, Y', strtotime($post['created_at'])); ?></td>
                                <td>
                                    <div class="flex items-center gap-2">
                                        <?php if ($post['status'] == 'published'): ?>
                                            <a href="<?php echo base_url('blog/post/' . $post['slug']); ?>"
                                               target="_blank"
                                               class="text-blue-400 hover:text-blue-600 transition-colors"
                                               title="View Post">
                                                <i class="fas fa-eye"></i>
                                            </a>
                                        <?php endif; ?>
                                        <a href="<?php echo base_url('admin/edit_blog_post/' . $post['id']); ?>"
                                           class="text-amber-400 hover:text-amber-600 transition-colors"
                                           title="Edit">
                                            <i class="fas fa-edit"></i>
                                        </a>
                                        <button
                                            hx-post="<?php echo base_url('admin/delete_blog_post/' . $post['id']); ?>"
                                            hx-confirm="Are you sure you want to delete this post? This cannot be undone."
                                            hx-target="closest tr"
                                            hx-swap="delete"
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
