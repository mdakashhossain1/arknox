<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <!-- Custom fonts and styles -->
    <link href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i" rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">

    <!-- CodeMirror CSS -->
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.css">
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Sitemap XML Management</h1>
                    <p class="mb-4">Edit and save the sitemap.xml file for your website.</p>

                    <div class="card shadow mb-4">
                        <div class="card-header py-3 d-flex justify-content-between align-items-center">
                            <h6 class="m-0 font-weight-bold text-primary">Edit Sitemap XML</h6>
                            <div>
                                <button type="button" class="btn btn-info btn-sm me-2" id="regenerateBlogSitemap">
                                    <i class="fas fa-sync-alt"></i> Regenerate Blog URLs
                                </button>
                                <button type="button" class="btn btn-success btn-sm" id="regenerateProductSitemap">
                                    <i class="fas fa-shopping-cart"></i> Regenerate Product URLs
                                </button>
                            </div>
                        </div>
                        <div class="card-body">
                            <form id="sitemapForm">
                                <textarea id="sitemapEditor" name="sitemap_content"><?php echo $sitemap_content; ?></textarea>

                                <button type="submit" class="btn btn-success mt-3">
                                    <i class="fas fa-save"></i> Save Changes
                                </button>
                            </form>
                        </div>
                    </div>
                </div>

            </div>

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

    <!-- JavaScript imports -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <!-- CodeMirror JavaScript -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/mode/xml/xml.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/addon/display/placeholder.min.js"></script>

    <script>
        // Initialize CodeMirror editor
        const editor = CodeMirror.fromTextArea(document.getElementById('sitemapEditor'), {
            lineNumbers: true,
            mode: 'xml',
            theme: 'default',
            placeholder: 'Enter your sitemap XML here...',
        });

        // Handle form submission
        $('#sitemapForm').on('submit', function(event) {
            event.preventDefault();
            const sitemapContent = editor.getValue();

            $.ajax({
                url: '<?php echo base_url("admin/save_sitemap"); ?>',
                type: 'POST',
                data: { sitemap_content: sitemapContent },
                success: function(response) {
                    const result = JSON.parse(response);
                    if (result.status === 'success') {
                        Swal.fire('Saved!', 'Sitemap updated successfully!', 'success');
                    } else {
                        Swal.fire('Error!', 'An error occurred while saving.', 'error');
                    }
                }
            });
        });

        // Handle regenerate blog sitemap button
        $('#regenerateBlogSitemap').on('click', function() {
            Swal.fire({
                title: 'Regenerate Blog URLs?',
                text: 'This will update the sitemap with all published blog posts. Continue?',
                icon: 'question',
                showCancelButton: true,
                confirmButtonColor: '#3085d6',
                cancelButtonColor: '#d33',
                confirmButtonText: 'Yes, regenerate!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?php echo base_url("admin/regenerate_blog_sitemap"); ?>',
                        type: 'POST',
                        success: function(response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Success!', result.message, 'success').then(() => {
                                    // Reload the page to show updated sitemap
                                    location.reload();
                                });
                            } else {
                                Swal.fire('Error!', result.message, 'error');
                            }
                        },
                        error: function() {
                            Swal.fire('Error!', 'An error occurred while regenerating the sitemap.', 'error');
                        }
                    });
                }
            });
        });

        // Handle regenerate product sitemap button
        $('#regenerateProductSitemap').on('click', function() {
            Swal.fire({
                title: 'Regenerate Product URLs?',
                text: 'This will update the sitemap with all active products. Continue?',
                icon: 'question',
                showCancelButton: true,
                confirmButtonColor: '#28a745',
                cancelButtonColor: '#d33',
                confirmButtonText: 'Yes, regenerate!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?php echo base_url("admin/regenerate_product_sitemap"); ?>',
                        type: 'POST',
                        success: function(response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Success!', result.message, 'success').then(() => {
                                    // Reload the page to show updated sitemap
                                    location.reload();
                                });
                            } else {
                                Swal.fire('Error!', result.message, 'error');
                            }
                        },
                        error: function() {
                            Swal.fire('Error!', 'An error occurred while regenerating the product sitemap.', 'error');
                        }
                    });
                }
            });
        });
    </script>

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
