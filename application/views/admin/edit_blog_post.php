<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo $title; ?></title>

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
                        <h1 class="h3 mb-0 text-gray-800">Edit Blog Post</h1>
                        <div>
                            <?php if ($post['status'] == 'published'): ?>
                                <a href="<?php echo base_url('blog/post/' . $post['slug']); ?>" target="_blank"
                                   class="d-none d-sm-inline-block btn btn-sm btn-info shadow-sm me-2">
                                    <i class="fas fa-eye fa-sm text-white-50"></i> View Post
                                </a>
                            <?php endif; ?>
                            <a href="<?php echo base_url('admin/blog_posts'); ?>" class="d-none d-sm-inline-block btn btn-sm btn-secondary shadow-sm">
                                <i class="fas fa-arrow-left fa-sm text-white-50"></i> Back to Posts
                            </a>
                        </div>
                    </div>

                    <form id="blogPostForm" enctype="multipart/form-data">
                        <div class="row">
                            <!-- Main Content -->
                            <div class="col-lg-8">
                                <!-- Post Content -->
                                <div class="card shadow mb-4">
                                    <div class="card-header py-3">
                                        <h6 class="m-0 font-weight-bold text-primary">Post Content</h6>
                                    </div>
                                    <div class="card-body">
                                        <div class="form-group">
                                            <label for="title">Title *</label>
                                            <input type="text" class="form-control" id="title" name="title"
                                                   value="<?php echo htmlspecialchars($post['title']); ?>" required>
                                        </div>

                                        <div class="form-group">
                                            <label for="slug">Slug (URL)</label>
                                            <input type="text" class="form-control" id="slug" name="slug"
                                                   value="<?php echo htmlspecialchars($post['slug']); ?>">
                                            <small class="form-text text-muted">SEO-friendly URL.</small>
                                        </div>

                                        <div class="form-group">
                                            <label for="content">Content *</label>
                                            <div id="editor">
                                                <?php echo $post['content']; ?>
                                            </div>
                                            <textarea id="content" name="content" style="display: none;"><?php echo htmlspecialchars($post['content']); ?></textarea>
                                        </div>

                                        <div class="form-group">
                                            <label for="excerpt">Excerpt</label>
                                            <textarea class="form-control" id="excerpt" name="excerpt" rows="3"><?php echo htmlspecialchars($post['excerpt']); ?></textarea>
                                            <small class="form-text text-muted">Short summary that appears in post listings.</small>
                                        </div>
                                    </div>
                                </div>

                                <!-- SEO Settings -->
                                <div class="card shadow mb-4">
                                    <div class="card-header py-3">
                                        <h6 class="m-0 font-weight-bold text-primary">SEO Settings</h6>
                                    </div>
                                    <div class="card-body">
                                        <div class="form-group">
                                            <label for="meta_title">Meta Title</label>
                                            <input type="text" class="form-control" id="meta_title" name="meta_title"
                                                   value="<?php echo htmlspecialchars($post['meta_title']); ?>">
                                            <small class="form-text text-muted">Title that appears in search results (60 chars recommended).</small>
                                        </div>

                                        <div class="form-group">
                                            <label for="meta_description">Meta Description</label>
                                            <textarea class="form-control" id="meta_description" name="meta_description" rows="3"><?php echo htmlspecialchars($post['meta_description']); ?></textarea>
                                            <small class="form-text text-muted">Description that appears in search results (160 chars recommended).</small>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Sidebar -->
                            <div class="col-lg-4">
                                <!-- Publish -->
                                <div class="card shadow mb-4">
                                    <div class="card-header py-3">
                                        <h6 class="m-0 font-weight-bold text-primary">Publish</h6>
                                    </div>
                                    <div class="card-body">
                                        <div class="form-group">
                                            <label for="status">Status</label>
                                            <select class="form-control" id="status" name="status">
                                                <option value="draft" <?php echo ($post['status'] == 'draft') ? 'selected' : ''; ?>>Draft</option>
                                                <option value="published" <?php echo ($post['status'] == 'published') ? 'selected' : ''; ?>>Published</option>
                                            </select>
                                        </div>

                                        <div class="mb-3">
                                            <small class="text-muted">
                                                <strong>Created:</strong> <?php echo date('M d, Y H:i', strtotime($post['created_at'])); ?><br>
                                                <strong>Updated:</strong> <?php echo date('M d, Y H:i', strtotime($post['updated_at'])); ?><br>
                                                <?php if ($post['published_at']): ?>
                                                    <strong>Published:</strong> <?php echo date('M d, Y H:i', strtotime($post['published_at'])); ?><br>
                                                <?php endif; ?>
                                                <strong>Views:</strong> <?php echo $post['views']; ?>
                                            </small>
                                        </div>

                                        <div class="d-flex justify-content-between">
                                            <button type="button" class="btn btn-secondary" onclick="saveDraft()">
                                                <i class="fas fa-save"></i> Save Draft
                                            </button>
                                            <button type="submit" class="btn btn-primary">
                                                <i class="fas fa-save"></i> Update
                                            </button>
                                        </div>
                                    </div>
                                </div>

                                <!-- Featured Image -->
                                <div class="card shadow mb-4">
                                    <div class="card-header py-3">
                                        <h6 class="m-0 font-weight-bold text-primary">Featured Image</h6>
                                    </div>
                                    <div class="card-body">
                                        <?php if ($post['featured_image']): ?>
                                            <div class="current-image mb-3">
                                                <img src="<?php echo base_url('uploads/blog/' . $post['featured_image']); ?>"
                                                     alt="Current featured image" class="img-fluid rounded">
                                                <small class="form-text text-muted">Current featured image</small>
                                            </div>
                                        <?php endif; ?>

                                        <div class="form-group">
                                            <label for="featured_image">Change Featured Image</label>
                                            <input type="file" class="form-control-file" id="featured_image" name="featured_image"
                                                   accept="image/*" onchange="previewImage(this)">
                                            <small class="form-text text-muted">Leave empty to keep current image. Recommended size: 1200x630px</small>
                                        </div>

                                        <div id="image_preview" class="mt-3" style="display: none;">
                                            <img id="preview_img" src="" alt="Preview" class="img-fluid rounded">
                                            <small class="form-text text-muted">New image preview</small>
                                        </div>
                                    </div>
                                </div>

                                <!-- Category -->
                                <div class="card shadow mb-4">
                                    <div class="card-header py-3">
                                        <h6 class="m-0 font-weight-bold text-primary">Category</h6>
                                    </div>
                                    <div class="card-body">
                                        <div class="form-group">
                                            <select class="form-control" id="category_id" name="category_id">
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
                                </div>

                                <!-- Tags -->
                                <div class="card shadow mb-4">
                                    <div class="card-header py-3">
                                        <h6 class="m-0 font-weight-bold text-primary">Tags</h6>
                                    </div>
                                    <div class="card-body">
                                        <div class="form-group">
                                            <select class="form-control" id="tag_ids" name="tag_ids[]" multiple>
                                                <?php foreach ($tags as $tag): ?>
                                                    <option value="<?php echo $tag['id']; ?>"
                                                            <?php echo in_array($tag['id'], $post_tags) ? 'selected' : ''; ?>>
                                                        <?php echo htmlspecialchars($tag['name']); ?>
                                                    </option>
                                                <?php endforeach; ?>
                                            </select>
                                            <small class="form-text text-muted">Select multiple tags for this post.</small>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </form>

                </div>
            </div>

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>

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

        // Initialize Select2 for tags
        $('#tag_ids').select2({
            placeholder: "Select tags",
            allowClear: true
        });

        // Preview image
        function previewImage(input) {
            if (input.files && input.files[0]) {
                const reader = new FileReader();
                reader.onload = function(e) {
                    $('#preview_img').attr('src', e.target.result);
                    $('#image_preview').show();
                };
                reader.readAsDataURL(input.files[0]);
            }
        }

        // Save as draft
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

        // Form submission
        $('#blogPostForm').on('submit', function(e) {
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

            Swal.fire({
                title: 'Updating...',
                allowOutsideClick: false,
                didOpen: () => {
                    Swal.showLoading();
                }
            });

            $.ajax({
                url: '<?php echo base_url("admin/update_blog_post/" . $post["id"]); ?>',
                type: 'POST',
                data: formData,
                processData: false,
                contentType: false,
                dataType: 'json',
                success: function(response) {
                    Swal.close();
                    if (response.status === 'success') {
                        Swal.fire({
                            title: 'Success!',
                            text: response.message,
                            icon: 'success'
                        }).then(() => {
                            window.location.href = '<?php echo base_url("admin/blog_posts"); ?>';
                        });
                    } else {
                        Swal.fire({
                            title: 'Error!',
                            text: response.message,
                            icon: 'error'
                        });
                    }
                },
                error: function() {
                    Swal.close();
                    Swal.fire({
                        title: 'Error!',
                        text: 'An error occurred while updating the post.',
                        icon: 'error'
                    });
                }
            });
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

</body>

</html>
