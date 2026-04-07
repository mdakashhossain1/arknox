<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Edit Portfolio Project</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Update an existing portfolio project</p>
        </div>
        <a href="<?php echo base_url('admin/portfolio_projects'); ?>" class="btn btn-sm btn-ghost gap-2">
            <i class="fas fa-arrow-left fa-sm"></i> Back to Projects
        </a>
    </div>

    <?php if ($this->session->flashdata('error')): ?>
    <div class="alert alert-error mb-4">
        <i class="fas fa-exclamation-circle"></i>
        <span><?php echo $this->session->flashdata('error'); ?></span>
    </div>
    <?php endif; ?>
    <?php if ($this->session->flashdata('success')): ?>
    <div class="alert alert-success mb-4">
        <i class="fas fa-check-circle"></i>
        <span><?php echo $this->session->flashdata('success'); ?></span>
    </div>
    <?php endif; ?>

    <form id="portfolioForm" action="<?php echo base_url('admin/update_portfolio_project'); ?>" method="post" enctype="multipart/form-data">
        <input type="hidden" name="project_id" value="<?php echo $project['id']; ?>">

        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">

            <!-- Main Content (2/3) -->
            <div class="lg:col-span-2 flex flex-col gap-6">

                <!-- Project Info Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-orange-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-folder-open text-orange-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Project Information</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-4">
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Project Title <span class="text-red-500">*</span></span></label>
                            <input type="text" name="title" class="input input-bordered w-full" value="<?php echo htmlspecialchars($project['title']); ?>" required>
                        </div>
                        <div class="grid grid-cols-2 gap-4">
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Category <span class="text-red-500">*</span></span></label>
                                <select name="category" class="select select-bordered w-full" required>
                                    <option value="web" <?php echo ($project['category'] == 'web') ? 'selected' : ''; ?>>Web Project</option>
                                    <option value="app" <?php echo ($project['category'] == 'app') ? 'selected' : ''; ?>>App Project</option>
                                </select>
                            </div>
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Project URL</span></label>
                                <input type="url" name="project_url" class="input input-bordered w-full" value="<?php echo htmlspecialchars($project['project_url']); ?>" placeholder="https://example.com">
                            </div>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Description</span></label>
                            <textarea name="description" rows="4" class="textarea textarea-bordered w-full"><?php echo htmlspecialchars($project['description']); ?></textarea>
                        </div>
                    </div>
                </div>

                <!-- Current Images Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-blue-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-images text-blue-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Current Images</h2>
                    </div>
                    <div class="p-6">
                        <?php if (!empty($project['images'])): ?>
                        <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-3">
                            <?php foreach ($project['images'] as $image): ?>
                            <div class="image-item rounded-lg overflow-hidden border <?php echo ($image['is_primary'] == 1) ? 'border-green-400 ring-2 ring-green-300' : 'border-base-300'; ?>">
                                <img src="<?php echo base_url('uploads/' . $image['image_name']); ?>"
                                     alt="Project Image"
                                     class="w-full object-cover"
                                     style="height:110px;object-fit:cover;">
                                <div class="p-2 flex flex-col gap-1.5">
                                    <?php if ($image['is_primary'] == 1): ?>
                                        <span class="badge badge-success badge-sm w-full justify-center">Primary</span>
                                    <?php else: ?>
                                        <button type="button"
                                                hx-post="<?php echo base_url('admin/set_primary_image'); ?>"
                                                hx-vals='{"image_id":"<?php echo $image['id']; ?>","project_id":"<?php echo $project['id']; ?>"}'
                                                hx-confirm="Set this as the primary image?"
                                                class="btn btn-xs btn-ghost border border-base-300 w-full">
                                            Set Primary
                                        </button>
                                    <?php endif; ?>
                                    <button type="button"
                                            hx-post="<?php echo base_url('admin/delete_project_image/' . $image['id']); ?>"
                                            hx-confirm="Delete this image? This cannot be undone."
                                            hx-target="closest .image-item"
                                            hx-swap="outerHTML"
                                            class="btn btn-xs btn-ghost text-red-400 hover:text-red-600 border border-base-300 w-full">
                                        <i class="fas fa-trash text-xs mr-1"></i> Delete
                                    </button>
                                </div>
                            </div>
                            <?php endforeach; ?>
                        </div>
                        <?php else: ?>
                        <p class="text-base-content/40 text-sm">No images available.</p>
                        <?php endif; ?>
                    </div>
                </div>

            </div>

            <!-- Sidebar (1/3) -->
            <div class="flex flex-col gap-6">

                <!-- Publish Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-green-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-paper-plane text-green-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Update</h2>
                    </div>
                    <div class="p-6">
                        <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 w-full">
                            <i class="fas fa-save mr-1"></i> Update Project
                        </button>
                    </div>
                </div>

                <!-- Add More Images Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-purple-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-plus-circle text-purple-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Add More Images</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-3">
                        <input type="file" id="project_images" name="project_images[]" accept="image/*" multiple
                               class="file-input file-input-bordered w-full file-input-sm">
                        <p class="text-xs text-base-content/50">JPG/PNG/GIF, max 2MB each.</p>
                        <div id="image-preview-container" class="grid grid-cols-2 gap-2 mt-1"></div>
                    </div>
                </div>

            </div>
        </div>
    </form>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function () {
    $('#project_images').on('change', function () {
        var files = this.files;
        var container = $('#image-preview-container');
        container.empty();
        for (var i = 0; i < files.length; i++) {
            (function (file) {
                var reader = new FileReader();
                reader.onload = function (e) {
                    container.append(
                        '<div class="rounded-lg overflow-hidden border border-base-300">' +
                        '<img src="' + e.target.result + '" class="w-full object-cover" style="height:80px;object-fit:cover;">' +
                        '<div class="p-1.5">' +
                        '<p class="text-xs text-base-content truncate">' + file.name + '</p>' +
                        '<p class="text-xs text-base-content/40">' + (file.size / (1024 * 1024)).toFixed(2) + ' MB</p>' +
                        '</div></div>'
                    );
                };
                reader.readAsDataURL(file);
            })(files[i]);
        }
    });
});
</script>
<?php end_js(); ?>
