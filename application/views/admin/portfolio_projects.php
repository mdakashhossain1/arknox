<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Portfolio Projects</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Manage portfolio projects displayed on the homepage and portfolio page</p>
        </div>
        <a href="<?php echo base_url('admin/add_portfolio_project'); ?>" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 gap-2">
            <i class="fas fa-plus fa-sm"></i> Add New Project
        </a>
    </div>

    <!-- Projects Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center justify-between">
            <h2 class="font-semibold text-base-content m-0">Portfolio Projects</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="projectsTable" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Image</th>
                        <th>Title</th>
                        <th>Category</th>
                        <th>Created Date</th>
                        <th>Actions</th>
                    </tr>
                </thead>
                <tbody>
                    <?php foreach ($projects as $project): ?>
                    <tr>
                        <td style="vertical-align:middle" class="text-sm text-base-content/60"><?php echo $project['id']; ?></td>
                        <td style="vertical-align:middle">
                            <?php if (!empty($project['image_name'])): ?>
                                <img src="<?php echo base_url('uploads/' . $project['image_name']); ?>"
                                     alt="Project Image"
                                     class="rounded object-cover" style="width:80px;height:55px;object-fit:cover;">
                            <?php else: ?>
                                <div class="w-20 h-14 rounded bg-base-200 flex items-center justify-center">
                                    <i class="fas fa-image text-base-content/30"></i>
                                </div>
                            <?php endif; ?>
                        </td>
                        <td style="vertical-align:middle" class="font-semibold text-base-content"><?php echo htmlspecialchars($project['title']); ?></td>
                        <td style="vertical-align:middle">
                            <span class="badge badge-ghost badge-sm"><?php echo ucfirst(htmlspecialchars($project['category'])); ?></span>
                        </td>
                        <td style="vertical-align:middle" class="text-sm text-base-content/60"><?php echo date('M d, Y', strtotime($project['created_at'])); ?></td>
                        <td style="vertical-align:middle" class="text-center">
                            <div class="flex items-center justify-center gap-3">
                                <a href="<?php echo base_url('admin/edit_portfolio_project/' . $project['id']); ?>"
                                   class="text-amber-400 hover:text-amber-600 transition-colors"
                                   title="Edit Project">
                                    <i class="far fa-pen-to-square text-base"></i>
                                </a>
                                <button type="button"
                                    hx-post="<?php echo base_url('admin/delete_portfolio_project/' . $project['id']); ?>"
                                    hx-confirm="Are you sure you want to delete this project? This cannot be undone."
                                    hx-target="closest tr"
                                    hx-swap="outerHTML"
                                    class="text-red-400 hover:text-red-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                    title="Delete Project">
                                    <i class="far fa-trash-can text-base"></i>
                                </button>
                            </div>
                        </td>
                    </tr>
                    <?php endforeach; ?>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function () {
    $('#projectsTable').DataTable({
        order: [[4, 'desc']],
        pageLength: 25,
        columnDefs: [{ orderable: false, targets: [1, 5] }],
        language: { emptyTable: 'No portfolio projects found' }
    });
});
</script>
<?php end_js(); ?>
