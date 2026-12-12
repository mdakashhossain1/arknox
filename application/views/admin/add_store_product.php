<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo isset($title) ? $title : 'Add Store Product'; ?></title>

    <?php $this->load->view('admin/adminheadertop') ?>

    <!-- Custom fonts and styles -->
    <link href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i" rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <style>
        .file-method-section {
            border: 1px solid #e3e6f0;
            border-radius: 0.35rem;
            padding: 1rem;
            background-color: #f8f9fc;
        }

        .url-input-group {
            background-color: white;
            border: 1px solid #d1d3e2;
            border-radius: 0.25rem;
            padding: 0.75rem;
        }

        .custom-control-label {
            font-weight: 500;
        }

        .custom-control-label i {
            margin-right: 0.25rem;
        }
    </style>
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">Add New Store Product</h1>
                        <a href="<?php echo base_url('admin/store_products'); ?>" class="d-none d-sm-inline-block btn btn-sm btn-secondary shadow-sm">
                            <i class="fas fa-arrow-left fa-sm text-white-50"></i> Back to Products
                        </a>
                    </div>

                    <!-- Add Product Form -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Product Information</h6>
                        </div>
                        <div class="card-body">
                            <form id="addProductForm" enctype="multipart/form-data">
                                <div class="row">
                                    <div class="col-md-8">
                                        <!-- Basic Information -->
                                        <div class="form-group">
                                            <label for="title">Product Title *</label>
                                            <input type="text" class="form-control" id="title" name="title" required>
                                        </div>

                                        <div class="form-group">
                                            <label for="slug">Slug</label>
                                            <input type="text" class="form-control" id="slug" name="slug" readonly>
                                            <small class="form-text text-muted">Auto-generated from title (URL-friendly version)</small>
                                        </div>

                                        <div class="form-group">
                                            <label for="short_description">Short Description *</label>
                                            <textarea class="form-control" id="short_description" name="short_description" rows="3" required></textarea>
                                        </div>

                                        <div class="form-group">
                                            <label for="description">Full Description * <small class="text-warning">(CKEditor 4.22.1 - Not Secure Version)</small></label>
                                            <textarea class="form-control" id="description" name="description" rows="8" required></textarea>
                                            <small class="form-text text-muted">Use the rich text editor to format your product description</small>
                                        </div>

                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="price">Price (₹) *</label>
                                                    <input type="number" class="form-control" id="price" name="price" step="0.01" required>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="discount_price">Discount Price (₹)</label>
                                                    <input type="number" class="form-control" id="discount_price" name="discount_price" step="0.01">
                                                </div>
                                            </div>
                                        </div>

                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="category_id">Category *</label>
                                                    <select class="form-control" id="category_id" name="category_id" required>
                                                        <option value="">Select Category</option>
                                                        <?php if (!empty($categories)): ?>
                                                            <?php foreach ($categories as $category): ?>
                                                                <option value="<?php echo $category['id']; ?>"><?php echo htmlspecialchars($category['name']); ?></option>
                                                            <?php endforeach; ?>
                                                        <?php endif; ?>
                                                    </select>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="status">Status *</label>
                                                    <select class="form-control" id="status" name="status" required>
                                                        <option value="draft">Draft</option>
                                                        <option value="active">Active</option>
                                                        <option value="inactive">Inactive</option>
                                                    </select>
                                                </div>
                                            </div>
                                        </div>

                                        <div class="form-group">
                                            <label for="technologies">Technologies Used</label>
                                            <input type="text" class="form-control" id="technologies" name="technologies" placeholder="e.g., PHP, MySQL, Bootstrap">
                                            <small class="form-text text-muted">Separate multiple technologies with commas</small>
                                        </div>

                                        <div class="form-group">
                                            <label for="demo_url">Demo URL</label>
                                            <input type="url" class="form-control" id="demo_url" name="demo_url" placeholder="https://example.com/demo">
                                        </div>

                                        <div class="row">
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="file_size">File Size</label>
                                                    <input type="text" class="form-control" id="file_size" name="file_size" placeholder="e.g., 2.5 MB">
                                                    <small class="form-text text-muted">Approximate size of downloadable files</small>
                                                </div>
                                            </div>
                                            <div class="col-md-6">
                                                <div class="form-group">
                                                    <label for="version">Version</label>
                                                    <input type="text" class="form-control" id="version" name="version" placeholder="e.g., 1.0" value="1.0">
                                                    <small class="form-text text-muted">Current version of the product</small>
                                                </div>
                                            </div>
                                        </div>

                                        <div class="form-group">
                                            <label for="features">Key Features</label>
                                            <textarea class="form-control" id="features" name="features" rows="4" placeholder="List the main features of your product..."></textarea>
                                            <small class="form-text text-muted">Describe the key features and functionality</small>
                                        </div>

                                        <div class="form-group">
                                            <label for="requirements">System Requirements</label>
                                            <textarea class="form-control" id="requirements" name="requirements" rows="3" placeholder="e.g., PHP 7.4+, MySQL 5.7+, Apache/Nginx..."></textarea>
                                            <small class="form-text text-muted">Technical requirements to run this product</small>
                                        </div>
                                    </div>

                                    <div class="col-md-4">
                                        <!-- Product Settings -->
                                        <div class="card">
                                            <div class="card-header">
                                                <h6 class="m-0 font-weight-bold text-primary">Product Settings</h6>
                                            </div>
                                            <div class="card-body">
                                                <div class="form-group">
                                                    <div class="custom-control custom-checkbox">
                                                        <input type="checkbox" class="custom-control-input" id="featured" name="featured" value="1">
                                                        <label class="custom-control-label" for="featured">Featured Product</label>
                                                    </div>
                                                </div>

                                                <div class="form-group">
                                                    <label for="featured_image">Featured Image</label>
                                                    <input type="file" class="form-control-file" id="featured_image" name="featured_image" accept="image/*">
                                                    <small class="form-text text-muted">Recommended size: 800x600px</small>
                                                </div>

                                                <div class="form-group">
                                                    <label for="gallery_images">Gallery Images</label>
                                                    <input type="file" class="form-control-file" id="gallery_images" name="gallery_images[]" accept="image/*" multiple>
                                                    <small class="form-text text-muted">You can select multiple images</small>
                                                </div>

                                                <div class="form-group">
                                                    <label>Product Files</label>

                                                    <!-- File Method Selection -->
                                                    <div class="mb-3">
                                                        <div class="custom-control custom-radio custom-control-inline">
                                                            <input type="radio" id="file_method_upload" name="file_method" class="custom-control-input" value="upload" checked>
                                                            <label class="custom-control-label" for="file_method_upload">
                                                                <i class="fas fa-upload"></i> Upload Files
                                                            </label>
                                                        </div>
                                                        <div class="custom-control custom-radio custom-control-inline">
                                                            <input type="radio" id="file_method_url" name="file_method" class="custom-control-input" value="url">
                                                            <label class="custom-control-label" for="file_method_url">
                                                                <i class="fas fa-link"></i> External URLs
                                                            </label>
                                                        </div>
                                                    </div>

                                                    <!-- File Upload Section -->
                                                    <div id="upload_section" class="file-method-section">
                                                        <input type="file" class="form-control-file" id="product_files" name="product_files[]" multiple>
                                                        <small class="form-text text-muted">
                                                            Upload files (ZIP, RAR, PDF, DOC, etc.) - Max 100MB per file
                                                        </small>
                                                    </div>

                                                    <!-- URL Input Section -->
                                                    <div id="url_section" class="file-method-section" style="display: none;">
                                                        <div id="url_inputs_container">
                                                            <div class="url-input-group mb-2">
                                                                <div class="row">
                                                                    <div class="col-md-6">
                                                                        <input type="url" class="form-control" name="file_urls[]" placeholder="https://example.com/file.zip">
                                                                    </div>
                                                                    <div class="col-md-4">
                                                                        <input type="text" class="form-control" name="file_names[]" placeholder="File name/description">
                                                                    </div>
                                                                    <div class="col-md-2">
                                                                        <select class="form-control" name="file_types[]">
                                                                            <option value="source_code">Source Code</option>
                                                                            <option value="documentation">Documentation</option>
                                                                            <option value="database">Database</option>
                                                                            <option value="zip_archive">ZIP Archive</option>
                                                                            <option value="additional">Additional</option>
                                                                        </select>
                                                                    </div>
                                                                </div>
                                                            </div>
                                                        </div>
                                                        <button type="button" class="btn btn-sm btn-outline-primary" id="add_url_input">
                                                            <i class="fas fa-plus"></i> Add Another URL
                                                        </button>
                                                        <small class="form-text text-muted d-block mt-2">
                                                            Enter external URLs for files hosted elsewhere (e.g., Google Drive, Dropbox, GitHub)
                                                        </small>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </div>

                                <div class="form-group mt-4">
                                    <button type="submit" class="btn btn-primary">
                                        <i class="fas fa-save"></i> Save Product
                                    </button>
                                    <a href="<?php echo base_url('admin/store_products'); ?>" class="btn btn-secondary">
                                        <i class="fas fa-times"></i> Cancel
                                    </a>
                                </div>
                            </form>
                        </div>
                    </div>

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

    <!-- CKEditor 4.22.1 (Not Secure Version - As Requested) -->
    <script src="https://cdn.ckeditor.com/4.22.1/standard/ckeditor.js"></script>

    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <script>
        $(document).ready(function() {
            // Initialize CKEditor 4.22.1 for Full Description (Not Secure Version)
            CKEDITOR.replace('description', {
                height: 400,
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
                ],
                // Security warning notice
                on: {
                    instanceReady: function() {
                        console.warn('⚠️ CKEditor 4.22.1 is not secure. Please upgrade to CKEditor 5 for production use.');
                    }
                }
            });

            // Auto-generate slug from title
            $('#title').on('input', function() {
                var title = $(this).val();
                var slug = generateSlug(title);
                $('#slug').val(slug);
            });

            // Function to generate slug
            function generateSlug(text) {
                return text
                    .toLowerCase()
                    .trim()
                    .replace(/[^\w\s-]/g, '') // Remove special characters
                    .replace(/[\s_-]+/g, '-') // Replace spaces and underscores with hyphens
                    .replace(/^-+|-+$/g, ''); // Remove leading/trailing hyphens
            }

            // Handle file method toggle
            $('input[name="file_method"]').on('change', function() {
                const method = $(this).val();
                $('.file-method-section').hide();

                if (method === 'upload') {
                    $('#upload_section').show();
                } else if (method === 'url') {
                    $('#url_section').show();
                }
            });

            // Add more URL inputs
            $('#add_url_input').on('click', function() {
                const urlInputGroup = `
                    <div class="url-input-group mb-2">
                        <div class="row">
                            <div class="col-md-6">
                                <input type="url" class="form-control" name="file_urls[]" placeholder="https://example.com/file.zip">
                            </div>
                            <div class="col-md-4">
                                <input type="text" class="form-control" name="file_names[]" placeholder="File name/description">
                            </div>
                            <div class="col-md-1">
                                <select class="form-control" name="file_types[]">
                                    <option value="source_code">Source Code</option>
                                    <option value="documentation">Documentation</option>
                                    <option value="database">Database</option>
                                    <option value="zip_archive">ZIP Archive</option>
                                    <option value="additional">Additional</option>
                                </select>
                            </div>
                            <div class="col-md-1">
                                <button type="button" class="btn btn-sm btn-outline-danger remove-url-input">
                                    <i class="fas fa-trash"></i>
                                </button>
                            </div>
                        </div>
                    </div>
                `;
                $('#url_inputs_container').append(urlInputGroup);
            });

            // Remove URL input
            $(document).on('click', '.remove-url-input', function() {
                $(this).closest('.url-input-group').remove();
            });

            // URL validation function
            function isValidUrl(string) {
                try {
                    new URL(string);
                    return true;
                } catch (_) {
                    return false;
                }
            }

            $('#addProductForm').on('submit', function(e) {
                e.preventDefault();

                // Update CKEditor data before submitting
                for (var instance in CKEDITOR.instances) {
                    CKEDITOR.instances[instance].updateElement();
                }

                // Validate file inputs based on selected method
                const fileMethod = $('input[name="file_method"]:checked').val();
                let validationError = '';

                if (fileMethod === 'url') {
                    // Validate URL inputs
                    const urls = $('input[name="file_urls[]"]');
                    const names = $('input[name="file_names[]"]');

                    urls.each(function(index) {
                        const url = $(this).val().trim();
                        const name = names.eq(index).val().trim();

                        if (url && !name) {
                            validationError = 'Please provide a name/description for all URL entries.';
                            return false;
                        }

                        if (url && !isValidUrl(url)) {
                            validationError = 'Please provide valid URLs.';
                            return false;
                        }
                    });
                }

                if (validationError) {
                    Swal.fire('Validation Error', validationError, 'error');
                    return;
                }

                var formData = new FormData(this);

                $.ajax({
                    url: '<?php echo base_url("admin/save_store_product"); ?>',
                    type: 'POST',
                    data: formData,
                    processData: false,
                    contentType: false,
                    dataType: 'json',
                    success: function(response) {
                        if (response.status === 'success') {
                            Swal.fire(
                                'Success!',
                                'Product has been added successfully.',
                                'success'
                            ).then(() => {
                                window.location.href = '<?php echo base_url("admin/store_products"); ?>';
                            });
                        } else {
                            Swal.fire(
                                'Error!',
                                response.message || 'Failed to add product.',
                                'error'
                            );
                        }
                    },
                    error: function() {
                        Swal.fire(
                            'Error!',
                            'An error occurred while adding the product.',
                            'error'
                        );
                    }
                });
            });
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
