<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="">
    <meta name="author" content="">

    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <!-- Custom fonts and styles -->
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- SweetAlert CSS and JS -->
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <!-- Custom fonts for this template -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">

    <!-- Custom styles for this template -->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <!-- Custom CSS for primary image styling -->
    <style>
        .primary-image-card {
            border: 2px solid #28a745 !important;
            background-color: #f8fff9 !important;
        }

        .primary-checkbox {
            transform: scale(1.2);
            margin-right: 8px;
        }

        .primary-label {
            color: #28a745;
            font-weight: bold;
        }

        .image-controls {
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-top: 8px;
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
                    <h1 class="h3 mb-2 text-gray-800">Edit Portfolio Project</h1>
                    <p class="mb-4">Update an existing portfolio project.</p>

                    <!-- Form Card -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Project Details</h6>
                        </div>
                        <div class="card-body">
                            <form id="portfolioForm" enctype="multipart/form-data">
                                <input type="hidden" name="project_id" value="<?php echo $project['id']; ?>">

                                <div class="form-group">
                                    <label for="title">Project Title</label>
                                    <input type="text" class="form-control" id="title" name="title" value="<?php echo $project['title']; ?>" required>
                                </div>

                                <div class="form-group">
                                    <label for="description">Project Description</label>
                                    <textarea class="form-control" id="description" name="description" rows="3"><?php echo $project['description']; ?></textarea>
                                </div>

                                <div class="form-group">
                                    <label for="category">Category</label>
                                    <select class="form-control" id="category" name="category" required>
                                        <option value="web" <?php echo ($project['category'] == 'web') ? 'selected' : ''; ?>>Web Project</option>
                                        <option value="app" <?php echo ($project['category'] == 'app') ? 'selected' : ''; ?>>App Project</option>
                                    </select>
                                </div>

                                <div class="form-group">
                                    <label for="project_url">Project URL (Optional)</label>
                                    <input type="url" class="form-control" id="project_url" name="project_url" value="<?php echo $project['project_url']; ?>">
                                </div>

                                <div class="form-group">
                                    <label>Current Images</label>
                                    <div class="row">
                                        <?php if (!empty($project['images'])): ?>
                                            <?php foreach ($project['images'] as $image): ?>
                                                <div class="col-md-3 mb-3">
                                                    <div class="card <?php echo ($image['is_primary'] == 1) ? 'primary-image-card' : ''; ?>">
                                                        <img src="<?php echo base_url('uploads/' . $image['image_name']); ?>" alt="Project Image" class="card-img-top" style="height: 150px; object-fit: cover;">
                                                        <div class="card-body p-2">
                                                            <div class="image-controls">
                                                                <div class="primary-control">
                                                                    <input type="checkbox"
                                                                           class="primary-checkbox set-primary"
                                                                           data-image-id="<?php echo $image['id']; ?>"
                                                                           <?php echo ($image['is_primary'] == 1) ? 'checked' : ''; ?>>
                                                                    <label class="<?php echo ($image['is_primary'] == 1) ? 'primary-label' : ''; ?>">
                                                                        <?php echo ($image['is_primary'] == 1) ? 'Primary Image' : 'Set as Primary'; ?>
                                                                    </label>
                                                                </div>
                                                                <button type="button" class="btn btn-sm btn-outline-danger delete-image" data-image-id="<?php echo $image['id']; ?>" title="Delete Image">
                                                                    <i class="fas fa-trash"></i>
                                                                </button>
                                                            </div>
                                                        </div>
                                                    </div>
                                                </div>
                                            <?php endforeach; ?>
                                        <?php else: ?>
                                            <div class="col-12">
                                                <p class="text-muted">No images available</p>
                                            </div>
                                        <?php endif; ?>
                                    </div>
                                </div>

                                <div class="form-group">
                                    <label for="project_images">Add More Images (Optional)</label>
                                    <input type="file" class="form-control-file" id="project_images" name="project_images[]" multiple>
                                    <small class="form-text text-muted">Upload additional images for this project (max 2MB each, JPG/PNG/GIF).</small>
                                </div>

                                <div id="image-preview-container" class="row mt-3 mb-3">
                                    <!-- Image previews will be displayed here -->
                                </div>

                                <button type="submit" class="btn btn-primary">
                                    <i class="fas fa-save"></i> Update Project
                                </button>
                                <a href="<?php echo base_url('admin/portfolio_projects'); ?>" class="btn btn-secondary">
                                    <i class="fas fa-arrow-left"></i> Back to Projects
                                </a>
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

    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <script src="https://cdn.jsdelivr.net/npm/browser-image-compression@2.0.0/dist/browser-image-compression.js"></script>

    <script>
        $(document).ready(function() {
            // Preview images when selected
            $('#project_images').on('change', function() {
                const files = this.files;
                const previewContainer = $('#image-preview-container');

                // Clear previous previews
                previewContainer.empty();

                if (files.length > 0) {
                    // Create preview for each selected file
                    for (let i = 0; i < files.length; i++) {
                        const file = files[i];
                        const reader = new FileReader();

                        reader.onload = function(e) {
                            const preview = `
                                <div class="col-md-3 mb-2">
                                    <div class="card">
                                        <img src="${e.target.result}" class="card-img-top" style="height: 150px; object-fit: cover;">
                                        <div class="card-body p-2">
                                            <p class="card-text small mb-0">${file.name}</p>
                                            <p class="card-text small text-muted">${(file.size / (1024 * 1024)).toFixed(2)} MB</p>
                                        </div>
                                    </div>
                                </div>
                            `;
                            previewContainer.append(preview);
                        };

                        reader.readAsDataURL(file);
                    }
                }
            });

            // Set image as primary (checkbox functionality)
            $('.set-primary').on('change', function() {
                const checkbox = $(this);
                const imageId = checkbox.data('image-id');
                const projectId = $('input[name="project_id"]').val();

                if (checkbox.is(':checked')) {
                    // Uncheck all other checkboxes first
                    $('.set-primary').not(this).prop('checked', false);

                    // Update visual styling
                    $('.card').removeClass('primary-image-card');
                    $('.primary-control label').removeClass('primary-label').text('Set as Primary');

                    // Set this card as primary
                    checkbox.closest('.card').addClass('primary-image-card');
                    checkbox.siblings('label').addClass('primary-label').text('Primary Image');

                    $.ajax({
                        url: '<?php echo base_url("admin/set_primary_image"); ?>',
                        type: 'POST',
                        data: {
                            image_id: imageId,
                            project_id: projectId
                        },
                        dataType: 'json',
                        success: function(response) {
                            if (response.status === 'success') {
                                Swal.fire({
                                    icon: 'success',
                                    title: 'Success!',
                                    text: 'Primary image updated.',
                                    showConfirmButton: false,
                                    timer: 1500
                                });
                            } else {
                                Swal.fire({
                                    icon: 'error',
                                    title: 'Error!',
                                    text: response.message || 'Failed to update primary image.'
                                });
                                // Revert checkbox state on error
                                checkbox.prop('checked', false);
                                checkbox.closest('.card').removeClass('primary-image-card');
                                checkbox.siblings('label').removeClass('primary-label').text('Set as Primary');
                            }
                        },
                        error: function() {
                            Swal.fire({
                                icon: 'error',
                                title: 'Error!',
                                text: 'An error occurred while updating primary image.'
                            });
                            // Revert checkbox state on error
                            checkbox.prop('checked', false);
                            checkbox.closest('.card').removeClass('primary-image-card');
                            checkbox.siblings('label').removeClass('primary-label').text('Set as Primary');
                        }
                    });
                } else {
                    // If unchecking, don't allow it (at least one image should be primary)
                    Swal.fire({
                        icon: 'warning',
                        title: 'Warning!',
                        text: 'At least one image must be set as primary.',
                        showConfirmButton: true
                    });
                    checkbox.prop('checked', true);
                }
            });

            // Delete image
            $('.delete-image').on('click', function() {
                const imageId = $(this).data('image-id');

                Swal.fire({
                    icon: 'warning',
                    title: 'Delete Image',
                    text: 'Are you sure you want to delete this image?',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, Delete',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?php echo base_url("admin/delete_project_image"); ?>/' + imageId,
                            type: 'POST',
                            dataType: 'json',
                            success: function(response) {
                                if (response.status === 'success') {
                                    Swal.fire({
                                        icon: 'success',
                                        title: 'Success!',
                                        text: 'Image deleted successfully.',
                                        showConfirmButton: false,
                                        timer: 1500
                                    }).then(() => {
                                        location.reload();
                                    });
                                } else {
                                    Swal.fire({
                                        icon: 'error',
                                        title: 'Error!',
                                        text: response.message || 'Failed to delete image.'
                                    });
                                }
                            }
                        });
                    }
                });
            });

            // Form submission
            $('#portfolioForm').on('submit', function(e) {
                e.preventDefault();

                const formData = new FormData(this);
                const files = $('#project_images')[0].files;

                // Check if any file exceeds 2MB
                let oversizedFiles = [];
                for (let i = 0; i < files.length; i++) {
                    if (files[i].size > 2 * 1024 * 1024) {
                        oversizedFiles.push({
                            index: i,
                            file: files[i]
                        });
                    }
                }

                if (oversizedFiles.length > 0) {
                    // Ask the user if they want to compress the images
                    Swal.fire({
                        icon: 'warning',
                        title: 'Some Images Exceed 2MB',
                        text: 'Do you want to compress them?',
                        showCancelButton: true,
                        confirmButtonText: 'Yes, Compress',
                        cancelButtonText: 'No, Keep Original'
                    }).then((result) => {
                        if (result.isConfirmed) {
                            // Compress oversized images
                            const compressionPromises = oversizedFiles.map(item => {
                                return imageCompression(item.file, {
                                    maxSizeMB: 2,
                                    maxWidthOrHeight: 1024,
                                    useWebWorker: true
                                }).then(compressedFile => {
                                    return {
                                        index: item.index,
                                        compressedFile: compressedFile
                                    };
                                });
                            });

                            Promise.all(compressionPromises).then(results => {
                                // Replace original files with compressed ones
                                results.forEach(result => {
                                    formData.delete(`project_images[${result.index}]`);
                                    formData.append('project_images[]', result.compressedFile, result.compressedFile.name);
                                });

                                // Submit the form
                                submitForm(formData);
                            });
                        } else {
                            // Submit the form without compression
                            submitForm(formData);
                        }
                    });
                } else {
                    // Submit the form without compression
                    submitForm(formData);
                }
            });

            function submitForm(formData) {
                // Show loading indicator
                Swal.fire({
                    title: 'Updating...',
                    text: 'Please wait while we update your project.',
                    allowOutsideClick: false,
                    didOpen: () => {
                        Swal.showLoading();
                    }
                });

                $.ajax({
                    url: '<?php echo base_url("admin/update_portfolio_project"); ?>',
                    type: 'POST',
                    data: formData,
                    processData: false,
                    contentType: false,
                    dataType: 'json',
                    success: function(response) {
                        if (response.status === 'success') {
                            Swal.fire({
                                icon: 'success',
                                title: 'Success!',
                                text: 'Project updated successfully.',
                                showConfirmButton: false,
                                timer: 2000
                            }).then(() => {
                                window.location.href = '<?php echo base_url("admin/portfolio_projects"); ?>';
                            });
                        } else {
                            Swal.fire({
                                icon: 'error',
                                title: 'Error!',
                                text: response.message || 'Failed to update project.'
                            });
                        }
                    },
                    error: function() {
                        Swal.fire({
                            icon: 'error',
                            title: 'Error!',
                            text: 'An error occurred while updating the project.'
                        });
                    }
                });
            }
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
