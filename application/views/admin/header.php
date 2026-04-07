<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

<?php start_css(); ?>
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.css">
<?php end_css(); ?>

                    <h1 class="h3 mb-2 text-gray-800">Head Code Management</h1>
                    <p class="mb-4">Add, update, or remove HTML head codes like Google Analytics scripts.</p>

                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Edit Head Code</h6>
                        </div>
                        <div class="card-body">
                            <form id="headCodeForm">
                                <textarea id="headCodeEditor" name="head_code"><?php echo $head_code; ?></textarea>

                                <button type="submit" class="btn btn-success mt-3">
                                    <i class="fas fa-save"></i> Save Changes
                                </button>
                            </form>
                        </div>
                    </div>

<?php start_js(); ?>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/codemirror.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/mode/javascript/javascript.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/mode/htmlmixed/htmlmixed.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/codemirror/5.65.1/addon/display/placeholder.min.js"></script>
    <script>
        // Initialize CodeMirror editor
        const editor = CodeMirror.fromTextArea(document.getElementById('headCodeEditor'), {
            lineNumbers: true,
            mode: 'htmlmixed',
            theme: 'default',
            placeholder: 'Enter your HTML head code here...',
        });

        // Handle form submission
        $('#headCodeForm').on('submit', function(event) {
            event.preventDefault();
            const headCode = editor.getValue();

            $.ajax({
                url: '<?php echo base_url("admin/save_head_code"); ?>',
                type: 'POST',
                data: { head_code: headCode },
                success: function(response) {
                    const result = JSON.parse(response);
                    if (result.status === 'success') {
                        Swal.fire('Saved!', 'Head code updated successfully!', 'success');
                    } else {
                        Swal.fire('Error!', 'An error occurred while saving.', 'error');
                    }
                }
            });
        });
    </script>
<?php end_js(); ?>
