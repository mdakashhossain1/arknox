<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <title>Robots.txt Management</title>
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

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
