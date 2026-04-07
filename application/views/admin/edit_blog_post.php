<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<?php start_css(); ?>
<link href="https://cdn.jsdelivr.net/npm/select2@4.1.0-rc.0/dist/css/select2.min.css" rel="stylesheet" />
<script src="https://cdn.ckeditor.com/4.22.1/standard/ckeditor.js"></script>
<?php end_css(); ?>

<div>
    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Edit Blog Post</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Update and manage this blog article</p>
        </div>
        <div class="flex items-center gap-2">
            <?php if ($post['status'] == 'published'): ?>
            <a href="<?php echo base_url('blog/post/' . $post['slug']); ?>" target="_blank" class="btn btn-sm btn-ghost gap-2">
                <i class="fas fa-eye fa-sm"></i> View Post
            </a>
            <?php endif; ?>
            <a href="<?php echo base_url('admin/blog_posts'); ?>" class="btn btn-sm btn-ghost gap-2">
                <i class="fas fa-arrow-left fa-sm"></i> Back to Posts
            </a>
        </div>
    </div>

    <?php if ($this->session->flashdata('error')): ?>
    <div class="alert alert-error mb-4">
        <i class="fas fa-exclamation-circle"></i>
        <span><?php echo $this->session->flashdata('error'); ?></span>
    </div>
    <?php endif; ?>

    <form id="blogPostForm" action="<?php echo base_url('admin/update_blog_post/' . $post['id']); ?>" method="post" enctype="multipart/form-data">
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">

            <!-- Main Content (2/3) -->
            <div class="lg:col-span-2 flex flex-col gap-6">

                <!-- Post Content Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-orange-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-pen text-orange-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">Post Content</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-4">
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Title <span class="text-red-500">*</span></span></label>
                            <input type="text" id="title" name="title" class="input input-bordered w-full"
                                   value="<?php echo htmlspecialchars($post['title']); ?>" required>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Slug (URL)</span></label>
                            <input type="text" id="slug" name="slug" class="input input-bordered w-full"
                                   value="<?php echo htmlspecialchars($post['slug']); ?>">
                            <p class="text-xs text-base-content/50 mt-1">SEO-friendly URL.</p>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Content <span class="text-red-500">*</span></span></label>
                            <div id="editor"><?php echo $post['content']; ?></div>
                            <textarea id="content" name="content" class="hidden"><?php echo htmlspecialchars($post['content']); ?></textarea>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Excerpt</span></label>
                            <textarea id="excerpt" name="excerpt" rows="3" class="textarea textarea-bordered w-full"><?php echo htmlspecialchars($post['excerpt']); ?></textarea>
                            <p class="text-xs text-base-content/50 mt-1">Short summary that appears in post listings.</p>
                        </div>
                    </div>
                </div>

                <!-- SEO Settings Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
                        <div class="w-8 h-8 rounded-lg bg-blue-100 flex items-center justify-center shrink-0">
                            <i class="fas fa-search text-blue-600 text-sm"></i>
                        </div>
                        <h2 class="font-semibold text-base-content m-0">SEO Settings</h2>
                    </div>
                    <div class="p-6 flex flex-col gap-4">
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Meta Title</span></label>
                            <input type="text" id="meta_title" name="meta_title" class="input input-bordered w-full"
                                   value="<?php echo htmlspecialchars($post['meta_title']); ?>">
                            <p class="text-xs text-base-content/50 mt-1">Title that appears in search results (60 chars recommended).</p>
                        </div>
                        <div>
                            <label class="label pb-1"><span class="label-text font-medium">Meta Description</span></label>
                            <textarea id="meta_description" name="meta_description" rows="3" class="textarea textarea-bordered w-full"><?php echo htmlspecialchars($post['meta_description']); ?></textarea>
                            <p class="text-xs text-base-content/50 mt-1">Description that appears in search results (160 chars recommended).</p>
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
                            <label class="label pb-1"><span class="label-text font-medium">Status</span></label>
                            <select id="status" name="status" class="select select-bordered w-full">
                                <option value="draft" <?php echo ($post['status'] == 'draft') ? 'selected' : ''; ?>>Draft</option>
                                <option value="published" <?php echo ($post['status'] == 'published') ? 'selected' : ''; ?>>Published</option>
                            </select>
                        </div>
                        <div class="text-xs text-base-content/50 space-y-1">
                            <div><span class="font-medium text-base-content/70">Created:</span> <?php echo date('M d, Y H:i', strtotime($post['created_at'])); ?></div>
                            <div><span class="font-medium text-base-content/70">Updated:</span> <?php echo date('M d, Y H:i', strtotime($post['updated_at'])); ?></div>
                            <?php if ($post['published_at']): ?>
                            <div><span class="font-medium text-base-content/70">Published:</span> <?php echo date('M d, Y H:i', strtotime($post['published_at'])); ?></div>
                            <?php endif; ?>
                            <div><span class="font-medium text-base-content/70">Views:</span> <?php echo $post['views']; ?></div>
                        </div>
                        <div class="flex flex-col gap-2">
                            <button type="button" id="saveDraftBtn" class="btn btn-ghost btn-sm w-full">
                                <i class="fas fa-save mr-1"></i> Save Draft
                            </button>
                            <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 w-full">
                                <i class="fas fa-save mr-1"></i> Update Post
                            </button>
                        </div>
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
                        <?php if ($post['featured_image']): ?>
                        <div class="mb-3">
                            <img src="<?php echo base_url('uploads/blog/' . $post['featured_image']); ?>"
                                 alt="Current featured image"
                                 class="rounded object-cover"
                                 style="width:120px;height:80px;object-fit:cover;">
                            <p class="text-xs text-base-content/50 mt-1">Current featured image</p>
                        </div>
                        <?php endif; ?>
                        <input type="file" id="featured_image" name="featured_image" accept="image/*"
                               class="file-input file-input-bordered w-full file-input-sm">
                        <p class="text-xs text-base-content/50 mt-2">Leave empty to keep current. Recommended: 1200×630px</p>
                        <div id="image-preview" class="mt-3 hidden">
                            <img id="preview-img" src="" alt="Preview" class="rounded-lg w-full object-cover max-h-40">
                            <p class="text-xs text-base-content/50 mt-1">New image preview</p>
                        </div>
                    </div>
                </div>

                <!-- Category Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300">
                        <h2 class="font-semibold text-base-content m-0">Category</h2>
                    </div>
                    <div class="p-6">
                        <select id="category_id" name="category_id" class="select select-bordered w-full">
                            <option value="">Select Category</option>
                            <?php foreach ($categories as $category): ?>
                            <option value="<?php echo $category['id']; ?>"
                                    <?php echo ($category['id'] == $post['category_id']) ? 'selected' : ''; ?>>
                                <?php echo htmlspecialchars($category['name']); ?>
                            </option>
                            <?php endforeach; ?>
                        </select>
                    </div>
                </div>

                <!-- Tags Card -->
                <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm">
                    <div class="px-6 py-4 border-b border-base-300">
                        <h2 class="font-semibold text-base-content m-0">Tags</h2>
                    </div>
                    <div class="p-6">
                        <select id="tag_ids" name="tag_ids[]" multiple class="w-full">
                            <?php foreach ($tags as $tag): ?>
                            <option value="<?php echo $tag['id']; ?>"
                                    <?php echo in_array($tag['id'], $post_tags) ? 'selected' : ''; ?>>
                                <?php echo htmlspecialchars($tag['name']); ?>
                            </option>
                            <?php endforeach; ?>
                        </select>
                    </div>
                </div>

            </div>
        </div>
    </form>
</div>

<?php start_js(); ?>
<script src="https://cdn.jsdelivr.net/npm/select2@4.1.0-rc.0/dist/js/select2.min.js"></script>
<script>
CKEDITOR.replace('editor', {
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
    $('#tag_ids').select2({ placeholder: 'Select tags', allowClear: true });

    $('#featured_image').on('change', function () {
        var file = this.files[0];
        if (file) {
            var reader = new FileReader();
            reader.onload = function (e) {
                $('#preview-img').attr('src', e.target.result);
                $('#image-preview').removeClass('hidden');
            };
            reader.readAsDataURL(file);
        }
    });

    $('#saveDraftBtn').on('click', function () {
        $('#status').val('draft');
        $('#blogPostForm').submit();
    });

    $('#blogPostForm').on('submit', function (e) {
        if (CKEDITOR.instances.editor) {
            var content = CKEDITOR.instances.editor.getData();
            if (!content || content.trim() === '' || content.trim() === '<p></p>' || content.trim() === '<p>&nbsp;</p>') {
                e.preventDefault();
                Swal.fire({ icon: 'error', title: 'Content Required', text: 'Please enter some content for the blog post.' });
                return false;
            }
            $('#content').val(content);
        }
    });
});
</script>
<?php end_js(); ?>
