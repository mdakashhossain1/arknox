<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="Admin Management Page">
    <meta name="author" content="">

    <title>Admin Management - Create Blog Post</title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">
    <link href="https://cdn.jsdelivr.net/npm/select2@4.1.0-rc.0/dist/css/select2.min.css" rel="stylesheet" />

    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <!-- CKEditor 4 -->
    <script src="https://cdn.ckeditor.com/4.22.1/standard/ckeditor.js"></script>
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">Create New Blog Post</h1>
                        <a href="<?php echo base_url('admin/blog_posts'); ?>" class="d-none d-sm-inline-block btn btn-sm btn-secondary shadow-sm">
                            <i class="fas fa-arrow-left fa-sm text-white-50"></i> Back to Blog Posts
                        </a>
                    </div>

                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Blog Post Details</h6>
                        </div>
                        <div class="card-body">
                            <form id="blogPostForm" enctype="multipart/form-data">

                                <div class="row">
                                    <div class="col-md-8">
                                        <div class="form-group">
                                            <label for="title">Blog Post Title *</label>
                                            <input type="text" class="form-control" id="title" name="title" required>
                                        </div>
                                    </div>
                                    <div class="col-md-4">
                                        <div class="form-group">
                                            <label for="status">Status</label>
                                            <select class="form-control" id="status" name="status">
                                                <option value="draft">Draft</option>
                                                <option value="published">Published</option>
                                            </select>
                                        </div>
                                    </div>
                                </div>

                                <div class="form-group">
                                    <label for="slug">Blog Post Slug (URL)</label>
                                    <input type="text" class="form-control" id="slug" name="slug"
                                        placeholder="Leave empty to auto-generate from title">
                                    <small class="form-text text-muted">SEO-friendly URL. Leave empty to
                                        auto-generate.</small>
                                </div>

                                <div class="form-group">
                                    <label for="excerpt">Excerpt</label>
                                    <textarea class="form-control" id="excerpt" name="excerpt" rows="3"
                                        placeholder="Brief description of the blog post"></textarea>
                                    <small class="form-text text-muted">Short summary that appears in blog post
                                        listings.</small>
                                </div>

                                <div class="row">
                                    <div class="col-md-6">
                                        <div class="form-group">
                                            <label for="category_id">Category</label>
                                            <select class="form-control" id="category_id" name="category_id">
                                                <option value="">Select Category</option>
                                                <?php if (isset($categories) && !empty($categories)): ?>
                                                    <?php foreach ($categories as $category): ?>
                                                        <option value="<?php echo $category['id']; ?>">
                                                            <?php echo htmlspecialchars($category['name']); ?>
                                                        </option>
                                                    <?php endforeach; ?>
                                                <?php endif; ?>
                                            </select>
                                        </div>
                                    </div>
                                    <div class="col-md-6">
                                        <div class="form-group">
                                            <label for="tag_ids">Tags</label>
                                            <select class="form-control" id="tag_ids" name="tag_ids[]" multiple>
                                                <?php if (isset($tags) && !empty($tags)): ?>
                                                    <?php foreach ($tags as $tag): ?>
                                                        <option value="<?php echo $tag['id']; ?>">
                                                            <?php echo htmlspecialchars($tag['name']); ?>
                                                        </option>
                                                    <?php endforeach; ?>
                                                <?php endif; ?>
                                            </select>
                                        </div>
                                    </div>
                                </div>

                                <div class="form-group">
                                    <label for="content">Full Content *</label>
                                    <div id="editor">
                                        <p>Write your blog post content here...</p>
                                    </div>
                                    <textarea id="content" name="content" style="display: none;"></textarea>
                                </div>

                                <hr class="my-4">
                                <h5 class="mb-3 text-gray-800">Featured Image</h5>
                                <div class="form-group">
                                    <label for="featured_image">Featured Image</label>
                                    <input type="file" class="form-control-file" id="featured_image"
                                        name="featured_image" accept="image/*">
                                    <small class="form-text text-muted">Recommended size: 1200x630px (max 2MB,
                                        JPG/PNG/GIF)</small>
                                </div>

                                <div id="image-preview-container" class="row mt-3 mb-3">
                                </div>

                                <hr class="my-4">
                                <h5 class="mb-3 text-gray-800">SEO Settings</h5>

                                <div class="form-group">
                                    <label for="meta_title">Meta Title</label>
                                    <input type="text" class="form-control" id="meta_title" name="meta_title"
                                        placeholder="Leave empty to use blog post title">
                                    <small class="form-text text-muted">Title that appears in search results (60 chars
                                        recommended).</small>
                                </div>

                                <div class="form-group">
                                    <label for="meta_description">Meta Description</label>
                                    <textarea class="form-control" id="meta_description" name="meta_description"
                                        rows="3" placeholder="Description for search engines"></textarea>
                                    <small class="form-text text-muted">Description that appears in search results (160
                                        chars recommended).</small>
                                </div>

                                <hr class="my-4">
                                <div class="d-flex justify-content-between">
                                    <a href="<?php echo base_url('admin/blog_posts'); ?>" class="btn btn-secondary">
                                        <i class="fas fa-arrow-left"></i> Back to Blog Posts
                                    </a>
                                    <div>
                                        <button type="button" class="btn btn-info mr-2" onclick="saveDraft()">
                                            <i class="fas fa-save"></i> Save Draft
                                        </button>
                                        <button type="submit" class="btn btn-primary">
                                            <i class="fas fa-plus"></i> Create Blog Post
                                        </button>
                                    </div>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>

                <?php $this->load->view('admin/footer'); ?>
            </div>
        </div>

    </div>

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>


    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

        <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>

    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <!-- Select2 -->
    <script src="https://cdn.jsdelivr.net/npm/select2@4.1.0-rc.0/dist/js/select2.min.js"></script>

    <script>
        // Initialize CKEditor 4
        CKEDITOR.replace('editor', {
            height: 300,
            toolbar: [
                { name: 'document', items: ['Source', '-', 'Save', 'NewPage', 'Preview', 'Print', '-', 'Templates'] },
                { name: 'clipboard', items: ['Cut', 'Copy', 'Paste', 'PasteText', 'PasteFromWord', '-', 'Undo', 'Redo'] },
                { name: 'editing', items: ['Find', 'Replace', '-', 'SelectAll', '-', 'Scayt'] },
                '/',
                { name: 'basicstyles', items: ['Bold', 'Italic', 'Underline', 'Strike', 'Subscript', 'Superscript', '-', 'CopyFormatting', 'RemoveFormat'] },
                { name: 'paragraph', items: ['NumberedList', 'BulletedList', '-', 'Outdent', 'Indent', '-', 'Blockquote', 'CreateDiv', '-', 'JustifyLeft', 'JustifyCenter', 'JustifyRight', 'JustifyBlock', '-', 'BidiLtr', 'BidiRtl'] },
                { name: 'links', items: ['Link', 'Unlink', 'Anchor'] },
                { name: 'insert', items: ['Image', 'Table', 'HorizontalRule', 'Smiley', 'SpecialChar', 'PageBreak', 'Iframe'] },
                '/',
                { name: 'styles', items: ['Styles', 'Format', 'Font', 'FontSize'] },
                { name: 'colors', items: ['TextColor', 'BGColor'] },
                { name: 'tools', items: ['Maximize', 'ShowBlocks'] }
            ]
        });

        $(document).ready(function () {
            // Initialize Select2 for tags
            $('#tag_ids').select2({
                placeholder: "Select tags",
                allowClear: true
            });

            // Initialize slug tracking
            let slugManuallyEdited = false;

            $('#slug').on('input', function() {
                slugManuallyEdited = true;
            });

            // Auto-generate slug from title
            $('#title').on('input', function () {
                if (!slugManuallyEdited || $('#slug').val() === '') {
                    let slug = $(this).val()
                        .toLowerCase()
                        .replace(/[^a-z0-9 -]/g, '')
                        .replace(/\s+/g, '-')
                        .replace(/-+/g, '-')
                        .replace(/^-+|-+$/g, '');
                    $('#slug').val(slug);
                }

                // Auto-fill meta title if empty
                if ($('#meta_title').val() === '') {
                    $('#meta_title').val($(this).val());
                }
            });

            // Auto-fill meta description from excerpt
            $('#excerpt').on('input', function () {
                if ($('#meta_description').val() === '') {
                    $('#meta_description').val($(this).val());
                }
            });

            // Preview featured image when selected
            $('#featured_image').on('change', function () {
                const file = this.files[0];
                const previewContainer = $('#image-preview-container');

                // Clear previous preview
                previewContainer.empty();

                if (file) {
                    const reader = new FileReader();

                    reader.onload = function (e) {
                        const preview = `
                        <div class="col-md-4">
                            <div class="card">
                                <img src="${e.target.result}" class="card-img-top" style="height: 200px; object-fit: cover;">
                                <div class="card-body p-2">
                                    <p class="card-text small mb-0">${file.name}</p>
                                    <p class="card-text small text-muted">${(file.size / (1024 * 1024)).toFixed(2)} MB</p>
                                    <span class="badge badge-primary">Featured Image</span>
                                </div>
                            </div>
                        </div>
                        `;
                        previewContainer.append(preview);
                    };

                    reader.readAsDataURL(file);
                }
            });

            // Form submission
            $('#blogPostForm').on('submit', function (e) {
                e.preventDefault();

                // Ensure CKEditor content is synchronized
                if (CKEDITOR.instances.editor) {
                    try {
                        // Multiple methods to ensure content is captured
                        CKEDITOR.instances.editor.updateElement();
                        const editorContent = CKEDITOR.instances.editor.getData();

                        // Set content in multiple ways to ensure it's captured
                        $('#content').val(editorContent);
                        document.getElementById('content').value = editorContent;

                        console.log('CKEditor content:', editorContent);
                        console.log('Content length:', editorContent.length);
                        console.log('Textarea value:', $('#content').val());

                        // Validate content is not empty (allow minimal content)
                        if (!editorContent || editorContent.trim() === '' || editorContent.trim() === '<p></p>' || editorContent.trim() === '<p>&nbsp;</p>') {
                            Swal.fire({
                                title: 'Error!',
                                text: 'Please enter some content for the blog post.',
                                icon: 'error'
                            });
                            return false;
                        }
                    } catch (error) {
                        console.error('Error extracting CKEditor content:', error);
                        Swal.fire({
                            title: 'Error!',
                            text: 'Error extracting editor content. Please try again.',
                            icon: 'error'
                        });
                        return false;
                    }
                } else {
                    console.log('CKEditor instance not found');
                    Swal.fire({
                        title: 'Error!',
                        text: 'Editor not ready. Please wait and try again.',
                        icon: 'error'
                    });
                    return false;
                }

                // Create FormData and manually append content to ensure it's included
                const formData = new FormData(this);
                const contentValue = $('#content').val();

                // Force add content to FormData
                formData.set('content', contentValue);

                console.log('Final content being sent:', contentValue);
                console.log('FormData content:', formData.get('content'));

                // Show loading indicator
                Swal.fire({
                    title: 'Creating Blog Post...',
                    text: 'Please wait while we create your blog post.',
                    allowOutsideClick: false,
                    didOpen: () => {
                        Swal.showLoading();
                    }
                });

                $.ajax({
                    url: '<?php echo base_url("admin/save_blog_post"); ?>',
                    type: 'POST',
                    data: formData,
                    processData: false,
                    contentType: false,
                    dataType: 'json',
                    success: function (response) {
                        if (response.status === 'success') {
                            Swal.fire({
                                icon: 'success',
                                title: 'Success!',
                                text: 'Blog post created successfully.',
                                showConfirmButton: false,
                                timer: 2000
                            }).then(() => {
                                window.location.href = '<?php echo base_url("admin/blog_posts"); ?>';
                            });
                        } else {
                            Swal.fire({
                                icon: 'error',
                                title: 'Error!',
                                text: response.message || 'Failed to create blog post.'
                            });
                        }
                    },
                    error: function (xhr, status, error) {
                        console.log('Error Response:', xhr.responseText);
                        Swal.fire({
                            icon: 'error',
                            title: 'Error!',
                            text: 'An error occurred while creating the blog post.'
                        });
                    }
                });
            });
        });

        // Save as draft function
        function saveDraft() {
            // Get content from CKEditor before saving
            if (CKEDITOR.instances.editor) {
                try {
                    // Force update of the textarea with CKEditor content
                    CKEDITOR.instances.editor.updateElement();
                    const editorContent = CKEDITOR.instances.editor.getData();

                    // Set content in multiple ways to ensure it's captured
                    $('#content').val(editorContent);
                    document.getElementById('content').value = editorContent;

                    console.log('Draft - CKEditor content:', editorContent);
                    console.log('Draft - Content length:', editorContent.length);
                } catch (error) {
                    console.error('Draft - Error extracting CKEditor content:', error);
                    return false;
                }
            } else {
                console.log('Draft - CKEditor instance not found');
                return false;
            }
            $('#status').val('draft');
            $('#blogPostForm').submit();
        }
    </script>

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

</body>

</html>
