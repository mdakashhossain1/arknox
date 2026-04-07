<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<div>
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Home Banner</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Upload and manage homepage banner images</p>
        </div>
    </div>

    <!-- Upload Form — loaded via htmx on page ready -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
            <div class="w-8 h-8 rounded-lg bg-orange-100 flex items-center justify-center shrink-0">
                <i class="fas fa-upload text-orange-600 text-sm"></i>
            </div>
            <h2 class="font-semibold text-base-content m-0">Upload Banner Image</h2>
        </div>
        <div class="p-6">
            <div id="upload-form-area"
                 hx-get="<?php echo base_url('ImageController/upload_form'); ?>"
                 hx-trigger="load"
                 hx-swap="innerHTML">
                <div class="flex justify-center py-4">
                    <span class="loading loading-spinner loading-md text-orange-500"></span>
                </div>
            </div>
        </div>
    </div>

    <!-- Banners Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300">
            <h2 class="font-semibold text-base-content m-0">Uploaded Banners</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table id="bannersTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Preview</th>
                        <th>Image URL</th>
                        <th>Upload Date</th>
                        <th>Actions</th>
                    </tr>
                </thead>
                <tbody>
                    <?php foreach ($images as $image): ?>
                    <tr>
                        <td style="vertical-align:middle"><?php echo $image['id']; ?></td>
                        <td style="vertical-align:middle">
                            <img src="<?php echo base_url('uploads/' . $image['image_name']); ?>"
                                 alt="Banner" class="w-16 h-10 object-cover rounded-lg border border-base-300">
                        </td>
                        <td style="vertical-align:middle">
                            <?php if (!empty($image['image_url'])): ?>
                                <a href="<?php echo htmlspecialchars($image['image_url']); ?>" target="_blank"
                                   class="text-blue-500 hover:underline text-xs">
                                    <?php echo htmlspecialchars($image['image_url']); ?>
                                </a>
                            <?php else: ?>
                                <span class="text-base-content/40 text-xs">—</span>
                            <?php endif; ?>
                        </td>
                        <td style="vertical-align:middle"><?php echo date('M d, Y', strtotime($image['upload_date'])); ?></td>
                        <td style="vertical-align:middle" class="text-center">
                            <button type="button" title="Delete"
                                    class="text-red-400 hover:text-red-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                    hx-post="<?php echo base_url('ImageController/delete_project_order/' . $image['id']); ?>"
                                    hx-target="closest tr"
                                    hx-swap="outerHTML"
                                    hx-confirm="Delete this banner image?">
                                <i class="far fa-trash-can text-base"></i>
                            </button>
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
    $('#bannersTable').DataTable({ order: [[3, 'desc']], pageLength: 25, columnDefs: [{ orderable: false, targets: [1, 4] }] });
});
</script>
<?php end_js(); ?>
