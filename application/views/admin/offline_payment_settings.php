<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="Offline Payment Settings">
    <meta name="author" content="">
    <title>Offline Payment Settings</title>
    <?php $this->load->view('admin/adminheadertop'); ?>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <!-- Include Summernote CSS -->
    <link href="https://cdn.jsdelivr.net/npm/summernote@0.8.18/dist/summernote-bs4.min.css" rel="stylesheet">
    <style>
        /* Custom styles for the editor */
        .note-editor.note-frame {
            border-radius: 0.35rem;
            border-color: #d1d3e2;
            box-shadow: 0 0.125rem 0.25rem 0 rgba(58, 59, 69, 0.2);
        }
        .note-editor.note-frame .note-statusbar {
            border-bottom-left-radius: 0.35rem;
            border-bottom-right-radius: 0.35rem;
        }
        .note-editor .note-toolbar {
            background-color: #f8f9fc;
            border-top-left-radius: 0.35rem;
            border-top-right-radius: 0.35rem;
        }
        /* Image preview styles */
        .note-image-preview {
            max-width: 100%;
            height: auto;
        }
        /* Preview content styles */
        #previewContent img {
            max-width: 100%;
            height: auto;
        }
        /* Card header with icon */
        .card-header-icon {
            margin-right: 0.5rem;
            color: #4e73df;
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
                    <!-- Page Heading -->
                    <div class="d-sm-flex align-items-center justify-content-between mb-4">
                        <h1 class="h3 mb-0 text-gray-800">
                            <i class="fas fa-credit-card card-header-icon"></i>Offline Payment Settings
                        </h1>
                    </div>
                    
                    <!-- Alert for feedback messages -->
                    <div id="alert-container"></div>
                    
                    <!-- Offline Payment Settings Card -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                            <h6 class="m-0 font-weight-bold text-primary">
                                <i class="fas fa-edit mr-1"></i>Payment Instructions Editor
                            </h6>
                            <div class="dropdown no-arrow">
                                <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink" data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                    <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                </a>
                                <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in" aria-labelledby="dropdownMenuLink">
                                    <div class="dropdown-header">Options:</div>
                                    <a class="dropdown-item" href="#" id="previewBtn"><i class="fas fa-eye mr-1"></i>Preview</a>
                                    <a class="dropdown-item" href="#" id="resetBtn"><i class="fas fa-undo mr-1"></i>Reset</a>
                                    <div class="dropdown-divider"></div>
                                    <a class="dropdown-item" href="#" id="helpBtn"><i class="fas fa-question-circle mr-1"></i>Help</a>
                                </div>
                            </div>
                        </div>
                        <div class="card-body">
                            <form id="offlinePaymentSettingsForm">
                                <div class="form-group">
                                    <label for="instructions">Payment Instructions (displayed to users)</label>
                                    <textarea id="instructions" name="instructions" class="form-control"><?php echo isset($settings['instructions']) ? $settings['instructions'] : ''; ?></textarea>
                                    <small class="form-text text-muted">Enter instructions for users on how to make offline payments. You can add images, formatting, and links.</small>
                                </div>
                                
                                <div class="form-group">
                                    <div class="custom-control custom-switch">
                                        <input type="checkbox" class="custom-control-input" id="is_active" name="is_active" <?php echo (isset($settings['is_active']) && $settings['is_active']) ? 'checked' : ''; ?>>
                                        <label class="custom-control-label" for="is_active">Enable Offline Payments</label>
                                    </div>
                                </div>
                                
                                <div class="mt-4">
                                    <button type="submit" class="btn btn-primary btn-icon-split">
                                        <span class="icon text-white-50">
                                            <i class="fas fa-save"></i>
                                        </span>
                                        <span class="text">Save Settings</span>
                                    </button>
                                    <button type="button" id="cancelBtn" class="btn btn-secondary btn-icon-split ml-2">
                                        <span class="icon text-white-50">
                                            <i class="fas fa-times"></i>
                                        </span>
                                        <span class="text">Cancel</span>
                                    </button>
                                </div>
                            </form>
                        </div>
                    </div>
                    
                    <!-- Preview Modal -->
                    <div class="modal fade" id="previewModal" tabindex="-1" role="dialog" aria-labelledby="previewModalLabel" aria-hidden="true">
                        <div class="modal-dialog modal-lg" role="document">
                            <div class="modal-content">
                                <div class="modal-header">
                                    <h5 class="modal-title" id="previewModalLabel">
                                        <i class="fas fa-eye mr-1"></i>Preview Payment Instructions
                                    </h5>
                                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                                        <span aria-hidden="true">&times;</span>
                                    </button>
                                </div>
                                <div class="modal-body">
                                    <div id="previewContent" class="border p-3 rounded bg-white"></div>
                                </div>
                                <div class="modal-footer">
                                    <button type="button" class="btn btn-secondary" data-dismiss="modal">Close</button>
                                </div>
                            </div>
                        </div>
                    </div>
                    
                    <!-- Help Modal -->
                    <div class="modal fade" id="helpModal" tabindex="-1" role="dialog" aria-labelledby="helpModalLabel" aria-hidden="true">
                        <div class="modal-dialog" role="document">
                            <div class="modal-content">
                                <div class="modal-header">
                                    <h5 class="modal-title" id="helpModalLabel">
                                        <i class="fas fa-question-circle mr-1"></i>Editor Help
                                    </h5>
                                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                                        <span aria-hidden="true">&times;</span>
                                    </button>
                                </div>
                                <div class="modal-body">
                                    <h6 class="font-weight-bold">Adding Images</h6>
                                    <p>Click the image icon in the toolbar and upload your image. Images will be converted to base64 format and stored directly in the content.</p>
                                    
                                    <h6 class="font-weight-bold">Formatting Text</h6>
                                    <p>Use the toolbar options to format your text. You can add headings, bold text, lists, and more.</p>
                                    
                                    <h6 class="font-weight-bold">Adding Links</h6>
                                    <p>Select the text you want to make into a link, then click the link icon in the toolbar.</p>
                                    
                                    <h6 class="font-weight-bold">Tables</h6>
                                    <p>Click the table icon to insert a table. You can add rows and columns as needed.</p>
                                    
                                    <h6 class="font-weight-bold">Preview</h6>
                                    <p>Click the Preview option in the dropdown menu to see how your content will appear to users.</p>
                                </div>
                                <div class="modal-footer">
                                    <button type="button" class="btn btn-primary" data-dismiss="modal">Got it!</button>
                                </div>
                            </div>
                        </div>
                    </div>
                    
                    <!-- Last Updated Info -->
                    <?php if (isset($settings['updated_at'])): ?>
                    <div class="card mb-4">
                        <div class="card-body py-2">
                            <small class="text-muted">
                                <i class="fas fa-clock mr-1"></i> Last updated: <?php echo date('F j, Y, g:i a', strtotime($settings['updated_at'])); ?>
                            </small>
                        </div>
                    </div>
                    <?php endif; ?>
                </div>
                <?php $this->load->view('admin/footer'); ?>
            </div>
        </div>

        <!-- JavaScript imports -->
        <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
        <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
        <!-- Include Summernote JS -->
        <script src="https://cdn.jsdelivr.net/npm/summernote@0.8.18/dist/summernote-bs4.min.js"></script>
        
        <script>
        $(document).ready(function() {
            // Store original content for cancel functionality
            let originalContent;
            
            // Initialize Summernote rich text editor with image upload
            $('#instructions').summernote({
                height: 400,
                focus: false,
                placeholder: 'Enter payment instructions here...',
                tabsize: 2,
                toolbar: [
                    ['style', ['style']],
                    ['font', ['bold', 'underline', 'clear']],
                    ['fontname', ['fontname']],
                    ['fontsize', ['fontsize']],
                    ['color', ['color']],
                    ['para', ['ul', 'ol', 'paragraph']],
                    ['table', ['table']],
                    ['insert', ['link', 'picture', 'video']],
                    ['view', ['fullscreen', 'codeview', 'help']]
                ],
                callbacks: {
                    onInit: function() {
                        originalContent = $(this).summernote('code');
                    },
                    onImageUpload: function(files) {
                        // Upload image and convert to base64
                        for (let i = 0; i < files.length; i++) {
                            uploadImageToBase64(files[i], this);
                        }
                    }
                },
                popover: {
                    image: [
                        ['image', ['resizeFull', 'resizeHalf', 'resizeQuarter', 'resizeNone']],
                        ['float', ['floatLeft', 'floatRight', 'floatNone']],
                        ['remove', ['removeMedia']]
                    ]
                }
            });
            
            // Function to upload image and convert to base64
            function uploadImageToBase64(file, editor) {
                const formData = new FormData();
                formData.append('file', file);
                
                $.ajax({
                    url: '<?php echo base_url("Admin/upload_editor_image"); ?>',
                    type: 'POST',
                    data: formData,
                    contentType: false,
                    processData: false,
                    dataType: 'json',
                    beforeSend: function() {
                        // Show loading indicator
                        Swal.fire({
                            title: 'Processing...',
                            html: 'Converting image to base64...',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading();
                            }
                        });
                    },
                    success: function(response) {
                        Swal.close();
                        if (response.status === 'success') {
                            // Insert base64 image into editor
                            $(editor).summernote('insertImage', response.url, function($image) {
                                $image.css('max-width', '100%');
                            });
                        } else {
                            Swal.fire('Error!', response.message || 'Failed to process image.', 'error');
                        }
                    },
                    error: function(xhr, status, error) {
                        Swal.close();
                        console.error("AJAX Error:", error);
                        Swal.fire('Error!', 'An unexpected error occurred processing the image.', 'error');
                    }
                });
            }
            
            // Preview button functionality
            $('#previewBtn').on('click', function(e) {
                e.preventDefault();
                const content = $('#instructions').summernote('code');
                $('#previewContent').html(content);
                $('#previewModal').modal('show');
            });
            
            // Help button functionality
            $('#helpBtn').on('click', function(e) {
                e.preventDefault();
                $('#helpModal').modal('show');
            });
            
            // Reset button functionality
            $('#resetBtn').on('click', function(e) {
                e.preventDefault();
                Swal.fire({
                    title: 'Are you sure?',
                    text: "This will reset your changes to the last saved version.",
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, reset it!',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $('#instructions').summernote('code', originalContent);
                        Swal.fire('Reset!', 'Your changes have been discarded.', 'success');
                    }
                });
            });
            
            // Cancel button functionality
            $('#cancelBtn').on('click', function(e) {
                e.preventDefault();
                if ($('#instructions').summernote('code') !== originalContent) {
                    Swal.fire({
                        title: 'Discard changes?',
                        text: "You have unsaved changes. Are you sure you want to discard them?",
                        icon: 'question',
                        showCancelButton: true,
                        confirmButtonText: 'Yes, discard',
                        cancelButtonText: 'No, keep editing'
                    }).then((result) => {
                        if (result.isConfirmed) {
                            window.location.reload();
                        }
                    });
                } else {
                    window.location.reload();
                }
            });
            
            // Handle form submission
            $('#offlinePaymentSettingsForm').on('submit', function(e) {
                e.preventDefault();
                
                const formData = {
                    instructions: $('#instructions').summernote('code'),
                    is_active: $('#is_active').is(':checked') ? 1 : 0
                };
                
                $.ajax({
                    url: '<?php echo base_url("Admin/update_offline_payment_settings"); ?>',
                    type: 'POST',
                    data: formData,
                    dataType: 'json',
                    beforeSend: function() {
                        // Disable the submit button
                        $('button[type="submit"]').prop('disabled', true);
                    },
                    success: function(response) {
                        $('button[type="submit"]').prop('disabled', false);
                        if (response.status === 'success') {
                            // Update the original content
                            originalContent = $('#instructions').summernote('code');
                            
                            Swal.fire({
                                title: 'Success!',
                                text: 'Offline payment settings have been updated.',
                                icon: 'success',
                                confirmButtonText: 'OK'
                            }).then((result) => {
                                // Reload page to refresh the "last updated" timestamp
                                location.reload();
                            });
                        } else {
                            Swal.fire('Error!', response.message || 'Failed to update settings.', 'error');
                        }
                    },
                    error: function(xhr, status, error) {
                        $('button[type="submit"]').prop('disabled', false);
                        console.error("AJAX Error:", error);
                        Swal.fire('Error!', 'An unexpected error occurred.', 'error');
                    }
                });
            });
        });
        </script>

            <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
     
    </body>
</html>