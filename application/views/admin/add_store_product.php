<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<?php start_css(); ?>
<script src="https://cdn.ckeditor.com/4.22.1/standard/ckeditor.js"></script>
<?php end_css(); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Add New Product</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Create a new digital product for the store</p>
        </div>
        <a href="<?php echo base_url('admin/store_products'); ?>" class="btn btn-sm btn-ghost gap-2">
            <i class="fas fa-arrow-left fa-sm"></i> Back to Products
        </a>
    </div>

    <?php if ($this->session->flashdata('error')): ?>
    <div class="alert alert-error mb-4">
        <i class="fas fa-exclamation-circle"></i>
        <span><?php echo $this->session->flashdata('error'); ?></span>
    </div>
    <?php endif; ?>

    <form id="productForm" action="<?php echo base_url('admin/save_store_product'); ?>" method="post" enctype="multipart/form-data">
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">

            <!-- Main Content (2/3) -->
            <div class="lg:col-span-2 flex flex-col gap-6">

                <!-- Basic Info Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-orange-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-box text-orange-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Product Information</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-4">
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Product Title <span class="text-red-500">*</span></span></label>
                            <input type="text" id="title" name="title" class="input input-bordered w-full" placeholder="Enter product title" required>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Slug</span></label>
                            <input type="text" id="slug" name="slug" class="input input-bordered w-full bg-base-200" placeholder="Auto-generated from title" readonly>
                            <p class="text-xs text-base-content/50 mt-1">URL-friendly version. Auto-generated from title.</p>
                        </div>
                        <div class="grid grid-cols-2 gap-4">
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Price (₹) <span class="text-red-500">*</span></span></label>
                                <input type="number" id="price" name="price" class="input input-bordered w-full" step="0.01" min="0" placeholder="0.00" required>
                            </div>
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Discount Price (₹)</span></label>
                                <input type="number" id="discount_price" name="discount_price" class="input input-bordered w-full" step="0.01" min="0" placeholder="Leave empty for none">
                            </div>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Short Description <span class="text-red-500">*</span></span></label>
                            <textarea id="short_description" name="short_description" rows="3" class="textarea textarea-bordered w-full" placeholder="Brief description shown in product listings" required></textarea>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Full Description <span class="text-red-500">*</span></span></label>
                            <textarea id="description" name="description" rows="8" class="textarea textarea-bordered w-full"></textarea>
                        </div>
                    </div>
                </div>

                <!-- Details Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-blue-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-list-check text-blue-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Product Details</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-4">
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Technologies Used</span></label>
                            <input type="text" id="technologies" name="technologies" class="input input-bordered w-full" placeholder="e.g., PHP, MySQL, Bootstrap">
                            <p class="text-xs text-base-content/50 mt-1">Separate multiple technologies with commas.</p>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Demo URL</span></label>
                            <input type="url" id="demo_url" name="demo_url" class="input input-bordered w-full" placeholder="https://example.com/demo">
                        </div>
                        <div class="grid grid-cols-2 gap-4">
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">File Size</span></label>
                                <input type="text" id="file_size" name="file_size" class="input input-bordered w-full" placeholder="e.g., 2.5 MB">
                            </div>
                            <div>
                                <label class="label pb-1"><span class="label-text font-medium">Version</span></label>
                                <input type="text" id="version" name="version" class="input input-bordered w-full" placeholder="e.g., 1.0" value="1.0">
                            </div>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Key Features</span></label>
                            <textarea id="features" name="features" rows="4" class="textarea textarea-bordered w-full" placeholder="List the main features of your product..."></textarea>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">System Requirements</span></label>
                            <textarea id="requirements" name="requirements" rows="3" class="textarea textarea-bordered w-full" placeholder="e.g., PHP 7.4+, MySQL 5.7+, Apache/Nginx..."></textarea>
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
                    <div class="p-6 flex flex-col gap-4">
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Status <span class="text-red-500">*</span></span></label>
                            <select id="status" name="status" class="select select-bordered w-full" required>
                                <option value="draft">Draft</option>
                                <option value="active">Active</option>
                                <option value="inactive">Inactive</option>
                            </select>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Category <span class="text-red-500">*</span></span></label>
                            <select id="category_id" name="category_id" class="select select-bordered w-full" required>
                                <option value="">Select Category</option>
                                <?php foreach ($categories as $category): ?>
                                <option value="<?php echo $category['id']; ?>"><?php echo htmlspecialchars($category['name']); ?></option>
                                <?php endforeach; ?>
                            </select>
                        </div>
                        <label class="flex items-center gap-3 cursor-pointer">
                            <input type="checkbox" id="featured" name="featured" value="1" class="checkbox checkbox-warning checkbox-sm">
                            <span class="label-text font-medium">Featured Product</span>
                        </label>
                        <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 w-full">
                            <i class="fas fa-plus mr-1"></i> Save Product
                        </button>
                    </div>
                </div>

                <!-- Featured Image Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-purple-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-image text-purple-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Featured Image</h2>
                    </div>
                    <div class="p-6">
                        <input type="file" id="featured_image" name="featured_image" accept="image/*" class="file-input file-input-bordered w-full file-input-sm">
                        <p class="text-xs text-base-content/50 mt-2">Recommended: 800×600px, max 5MB</p>
                        <div id="featured-preview" class="mt-3 hidden">
                            <img id="featured-preview-img" src="" alt="Preview" class="rounded object-cover" style="width:120px;height:80px;object-fit:cover;">
                        </div>
                    </div>
                </div>

                <!-- Gallery Images Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-cyan-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-images text-cyan-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Gallery Images</h2>
                    </div>
                    <div class="p-6">
                        <input type="file" id="gallery_images" name="gallery_images[]" accept="image/*" multiple class="file-input file-input-bordered w-full file-input-sm">
                        <p class="text-xs text-base-content/50 mt-2">Select multiple images for the gallery.</p>
                    </div>
                </div>

                <!-- Product Files Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm"
                     x-data="{ fileMethod: 'upload', urlInputs: [{ url: '', name: '', type: 'source_code' }] }">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-amber-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-file-zipper text-amber-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Product Files</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-4">
                        <!-- File Method Toggle -->
                        <div class="flex gap-4">
                            <label class="flex items-center gap-2 cursor-pointer">
                                <input type="radio" name="file_method" value="upload" class="radio radio-warning radio-sm" @click="fileMethod = 'upload'" checked>
                                <span class="text-sm font-medium"><i class="fas fa-upload mr-1 opacity-60"></i> Upload Files</span>
                            </label>
                            <label class="flex items-center gap-2 cursor-pointer">
                                <input type="radio" name="file_method" value="url" class="radio radio-warning radio-sm" @click="fileMethod = 'url'">
                                <span class="text-sm font-medium"><i class="fas fa-link mr-1 opacity-60"></i> External URLs</span>
                            </label>
                        </div>

                        <!-- Upload Section -->
                        <div x-show="fileMethod === 'upload'">
                            <input type="file" name="product_files[]" multiple class="file-input file-input-bordered w-full file-input-sm">
                            <p class="text-xs text-base-content/50 mt-2">ZIP, RAR, PDF, DOC, etc. — Max 100MB per file</p>
                        </div>

                        <!-- URL Section -->
                        <div x-show="fileMethod === 'url'" class="flex flex-col gap-3">
                            <template x-for="(item, i) in urlInputs" :key="i">
                                <div class="bg-base-200 rounded-lg p-3 flex flex-col gap-2">
                                    <input type="url" name="file_urls[]" x-model="item.url" class="input input-bordered input-sm w-full" placeholder="https://example.com/file.zip">
                                    <div class="flex gap-2">
                                        <input type="text" name="file_names[]" x-model="item.name" class="input input-bordered input-sm flex-1" placeholder="File name/description">
                                        <select name="file_types[]" x-model="item.type" class="select select-bordered select-sm w-32">
                                            <option value="source_code">Source Code</option>
                                            <option value="documentation">Docs</option>
                                            <option value="database">Database</option>
                                            <option value="zip_archive">ZIP Archive</option>
                                            <option value="additional">Additional</option>
                                        </select>
                                        <button type="button" @click="urlInputs.splice(i, 1)"
                                                class="btn btn-ghost btn-sm btn-square text-red-400 hover:text-red-600" x-show="urlInputs.length > 1">
                                            <i class="fas fa-trash text-xs"></i>
                                        </button>
                                    </div>
                                </div>
                            </template>
                            <button type="button" @click="urlInputs.push({ url: '', name: '', type: 'source_code' })"
                                    class="btn btn-ghost btn-sm gap-2 self-start">
                                <i class="fas fa-plus text-xs"></i> Add Another URL
                            </button>
                            <p class="text-xs text-base-content/50">External URLs (Google Drive, Dropbox, GitHub, etc.)</p>
                        </div>
                    </div>
                </div>

            </div>
        </div>
    </form>
</div>

<?php start_js(); ?>
<script>
CKEDITOR.replace('description', {
    height: 350,
    toolbar: [
        { name: 'clipboard', items: ['Cut', 'Copy', 'Paste', 'PasteText', 'PasteFromWord', '-', 'Undo', 'Redo'] },
        { name: 'basicstyles', items: ['Bold', 'Italic', 'Underline', 'Strike', '-', 'RemoveFormat'] },
        { name: 'paragraph', items: ['NumberedList', 'BulletedList', '-', 'Outdent', 'Indent', '-', 'Blockquote', '-', 'JustifyLeft', 'JustifyCenter', 'JustifyRight', 'JustifyBlock'] },
        { name: 'links', items: ['Link', 'Unlink'] },
        { name: 'insert', items: ['Image', 'Table', 'HorizontalRule'] },
        '/',
        { name: 'styles', items: ['Styles', 'Format', 'Font', 'FontSize'] },
        { name: 'colors', items: ['TextColor', 'BGColor'] },
        { name: 'tools', items: ['Maximize', 'Source'] }
    ]
});

$(document).ready(function () {
    $('#title').on('input', function () {
        $('#slug').val($(this).val().toLowerCase().replace(/[^\w\s-]/g, '').replace(/[\s_-]+/g, '-').replace(/^-+|-+$/g, ''));
    });

    $('#featured_image').on('change', function () {
        var file = this.files[0];
        if (file) {
            var reader = new FileReader();
            reader.onload = function (e) {
                $('#featured-preview-img').attr('src', e.target.result);
                $('#featured-preview').removeClass('hidden');
            };
            reader.readAsDataURL(file);
        }
    });

    $('#productForm').on('submit', function (e) {
        if (CKEDITOR.instances.description) {
            $('#description').val(CKEDITOR.instances.description.getData());
        }
    });
});
</script>
<?php end_js(); ?>
