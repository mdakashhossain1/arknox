<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Add Portfolio Project</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Add a new project to showcase in the portfolio section</p>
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

    <form id="portfolioForm" action="<?php echo base_url('admin/save_portfolio_project'); ?>" method="post" enctype="multipart/form-data">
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
                            <input type="text" name="title" class="input input-bordered w-full" placeholder="Enter project title" required>
                        </div>
                        <div class="grid grid-cols-2 gap-4">
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Category <span class="text-red-500">*</span></span></label>
                                <select name="category" class="select select-bordered w-full" required>
                                    <option value="web">Web Project</option>
                                    <option value="app">App Project</option>
                                </select>
                            </div>
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Project URL</span></label>
                                <input type="url" name="project_url" class="input input-bordered w-full" placeholder="https://example.com">
                            </div>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Description</span></label>
                            <textarea name="description" rows="4" class="textarea textarea-bordered w-full" placeholder="Describe the project..."></textarea>
                        </div>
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
                        <h2 class="font-semibold text-base-content m-0">Publish</h2>
                    </div>
                    <div class="p-6">
                        <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 w-full">
                            <i class="fas fa-plus mr-1"></i> Save Project
                        </button>
                    </div>
                </div>

                <!-- Project Images Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-purple-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-images text-purple-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Project Images</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-3">
                        <input type="file" id="project_images" name="project_images[]" accept="image/*" multiple required
                               class="file-input file-input-bordered w-full file-input-sm">
                        <p class="text-xs text-base-content/50">JPG/PNG/GIF, max 2MB each. First image will be set as primary.</p>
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
            (function (file, index) {
                var reader = new FileReader();
                reader.onload = function (e) {
                    var primaryBadge = index === 0 ? '<span class="badge badge-warning badge-xs mt-1">Primary</span>' : '';
                    container.append(
                        '<div class="rounded-lg overflow-hidden border border-base-300">' +
                        '<img src="' + e.target.result + '" class="w-full object-cover" style="height:80px;object-fit:cover;">' +
                        '<div class="p-1.5">' +
                        '<p class="text-xs text-base-content truncate">' + file.name + '</p>' +
                        '<p class="text-xs text-base-content/40">' + (file.size / (1024 * 1024)).toFixed(2) + ' MB</p>' +
                        primaryBadge +
                        '</div></div>'
                    );
                };
                reader.readAsDataURL(file);
            })(files[i], i);
        }
    });
});
</script>
<?php end_js(); ?>
