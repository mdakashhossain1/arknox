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
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- Custom styles for this template -->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <!-- Custom styles for this page -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">

</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>


                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Home banner</h1>
                    <p class="mb-4">Update home banner.</p>

                    <!-- Upload image -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Upload images</h6>
                        </div>
                        <div class="card-body">
                            <form id="uploadForm" enctype="multipart/form-data">
                                <div class="mb-3">
                                    <label for="image" class="form-label">Choose Image</label>
                                    <input type="file" class="form-control" id="image" name="image" required>
                                </div>

                                <div class="mb-3">
                                    <label for="url" class="form-label">Image URL (Optional)</label>
                                    <select class="form-select" id="url_type" name="url_type" required>
                                        <option value="" disabled selected>Select URL Requirement</option>
                                        <option value="required">Required</option>
                                        <option value="optional">Optional</option>
                                    </select>
                                    <input type="url" class="form-control mt-2" id="url" name="url"
                                        placeholder="Enter URL" disabled>
                                </div>

                                <button type="submit" class="btn btn-success btn-icon-split">

                                    <span class="icon text-white-50">
                                        <i class="fas fa-check"></i>
                                    </span>
                                    <span class="text">Upload the image</span>
                                </button>
                            </form>
                        </div>
                    </div>
                </div>


                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Upload images</h1>

                    <!-- DataTable to Display Records -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Active Projects</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="projectsTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Photo</th>
                                            <th>Image URl</th>
                                            <th>Upload Date</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php foreach ($images as $image): ?>
                                            <tr>
                                                <td><?php echo $image['id']; ?></td>
                                                <td>
                                                    <img src="<?php echo base_url('uploads/' . $image['image_name']); ?>"
                                                        alt="Client Picture" style="width: 50px; height: 50px;">
                                                </td>
                                                <td><?php echo $image['image_url'] ?></td>
                                                <td><?php echo $image['upload_date'] ?></td>
                                                <td>
                                                    <button class="delete-project btn btn-sm btn-danger delete-btn"
                                                        data-id="<?= $image['id'] ?>"><i class="fa fa-trash"></i>
                                                    </button>
                                                </td>
                                            </tr>
                                        <?php endforeach; ?>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                </div>

            </div>

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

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

    <!-- Page level plugins -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>

    <!-- Page level custom scripts -->
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/datatables-demo.js"></script>

    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <script
        src="https://cdn.jsdelivr.net/npm/browser-image-compression@2.0.0/dist/browser-image-compression.js"></script>

    <script>
        // Handle the form submission with AJAX
        document.getElementById('uploadForm').addEventListener('submit', function (event) {
            event.preventDefault();
            var formData = new FormData(this);

            // Get the selected file
            var file = document.getElementById('image').files[0];

            // Check if the file size exceeds 2MB
            if (file.size > 2 * 1024 * 1024) {
                // Ask the user if they want to compress the image
                Swal.fire({
                    icon: 'warning',
                    title: 'Image Size Exceeds 2MB',
                    text: 'Do you want to compress it?',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, Compress',
                    cancelButtonText: 'No, Keep Original'
                }).then((result) => {
                    if (result.isConfirmed) {
                        // Compress the image
                        imageCompression(file, {
                            maxSizeMB: 2,
                            maxWidthOrHeight: 1024,
                            useWebWorker: true
                        }).then((compressedFile) => {
                            // Replace the original file with the compressed file
                            formData.set('image', compressedFile, compressedFile.name);

                            // Send the form data to the server
                            fetch('<?= base_url('ImageController/save_image') ?>', {
                                method: 'POST',
                                body: formData
                            })
                                .then(response => response.json())
                                .then(data => {
                                    if (data.status === 'success') {
                                        // Show SweetAlert success message
                                        Swal.fire({
                                            icon: 'success',
                                            title: 'Image Uploaded Successfully!',
                                            text: data.message,
                                            showConfirmButton: false,
                                            timer: 2000
                                        }).then(() => {
                                            // Redirect to the homepage or reload the page
                                            window.location.href = '<?= base_url('ImageController/upload_image') ?>';
                                        });
                                    } else {
                                        // Show SweetAlert error message
                                        Swal.fire({
                                            icon: 'error',
                                            title: 'Oops...',
                                            text: data.message
                                        });
                                    }
                                });
                        });
                    } else {
                        // Send the form data to the server without compression
                        fetch('<?= base_url('ImageController/save_image') ?>', {
                            method: 'POST',
                            body: formData
                        })
                            .then(response => response.json())
                            .then(data => {
                                if (data.status === 'success') {
                                    // Show SweetAlert success message
                                    Swal.fire({
                                        icon: 'success',
                                        title: 'Image Uploaded Successfully!',
                                        text: data.message,
                                        showConfirmButton: false,
                                        timer: 2000
                                    }).then(() => {
                                        // Redirect to the homepage or reload the page
                                        window.location.href = '<?= base_url('ImageController/upload_image') ?>';
                                    });
                                } else {
                                    // Show SweetAlert error message
                                    Swal.fire({
                                        icon: 'error',
                                        title: 'Oops...',
                                        text: data.message
                                    });
                                }
                            });
                    }
                });
            } else {
                // Send the form data to the server without compression
                fetch('<?= base_url('ImageController/save_image') ?>', {
                    method: 'POST',
                    body: formData
                })
                    .then(response => response.json())
                    .then(data => {
                        if (data.status === 'success') {
                            // Show SweetAlert success message
                            Swal.fire({
                                icon: 'success',
                                title: 'Image Uploaded Successfully!',
                                text: data.message,
                                showConfirmButton: false,
                                timer: 2000
                            }).then(() => {
                                // Redirect to the homepage or reload the page
                                window.location.href = '<?= base_url('ImageController/upload_image') ?>';
                            });
                        } else {
                            // Show SweetAlert error message
                            Swal.fire({
                                icon: 'error',
                                title: 'Oops...',
                                text: data.message
                            });
                        }
                    });
            }
        });

        // Enable/Disable URL input based on dropdown selection
        document.getElementById('url_type').addEventListener('change', function () {
            var urlInput = document.getElementById('url');
            urlInput.disabled = this.value === 'optional';
            urlInput.required = this.value === 'required';
        });
    </script>

    <script>
        $(document).on('click', '.delete-project', function () {
            const imagesid = $(this).data('id');

            Swal.fire({
                title: 'Are you sure?',
                text: 'This will delete the project and associated files!',
                icon: 'warning',
                showCancelButton: true,
                confirmButtonText: 'Yes, delete it!',
                cancelButtonText: 'Cancel'
            }).then((result) => {
                if (result.isConfirmed) {
                    // AJAX request to delete the project
                    $.ajax({
                        url: '<?= site_url("ImageController/delete_project_order") ?>/' + imagesid,
                        type: 'POST',
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Deleted!', 'The project has been deleted.', 'success')
                                    .then(() => {
                                        // Reload the page after deletion is confirmed
                                        location.reload();
                                    });
                            } else {
                                Swal.fire('Error!', 'An error occurred while deleting the project.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error!', 'An error occurred while deleting the project.', 'error');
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