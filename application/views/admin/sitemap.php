<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

<?php start_css(); ?>
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.css">
<?php end_css(); ?>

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

<?php start_js(); ?>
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
<?php end_js(); ?>
