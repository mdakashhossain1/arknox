<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

<?php start_css(); ?>
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.css">
<?php end_css(); ?>

                    <h1 class="h3 mb-2 text-gray-800">Robots.txt Management</h1>
                    <p class="mb-4">Edit and save the robots.txt file for your website.</p>

                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Edit Robots.txt</h6>
                        </div>
                        <div class="card-body">
                            <form id="robotsForm">
                                <textarea id="robotsEditor" name="robots_content"><?php echo $robots_content; ?></textarea>

                                <button type="submit" class="btn btn-success mt-3">
                                    <i class="fas fa-save"></i> Save Changes
                                </button>
                            </form>
                        </div>
                    </div>

<?php start_js(); ?>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/mode/properties/properties.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/addon/display/placeholder.min.js"></script>
    <script>
        // Initialize CodeMirror editor
        const editor = CodeMirror.fromTextArea(document.getElementById('robotsEditor'), {
            lineNumbers: true,
            mode: 'properties',
            theme: 'default',
            placeholder: 'Enter your robots.txt rules here...',
        });

        // Handle form submission
        $('#robotsForm').on('submit', function(event) {
            event.preventDefault();
            const robotsContent = editor.getValue();

            $.ajax({
                url: '<?php echo base_url("admin/save_robots"); ?>',
                type: 'POST',
                data: { robots_content: robotsContent },
                success: function(response) {
                    const result = JSON.parse(response);
                    if (result.status === 'success') {
                        Swal.fire('Saved!', 'Robots.txt updated successfully!', 'success');
                    } else {
                        Swal.fire('Error!', 'An error occurred while saving.', 'error');
                    }
                }
            });
        });
    </script>
<?php end_js(); ?>
