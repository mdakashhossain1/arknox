<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <title><?php echo $title; ?></title>

    <?php $this->load->view('admin/adminheadertop') ?>

    <!-- Custom fonts and styles -->
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Testimonials</h1>
                    <p class="mb-4">Add and manage testimonials.</p>

                    <!-- Add Testimonial Form -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Add Testimonial</h6>
                        </div>
                        <div class="card-body">
                            <form id="testimonialForm">
                                <div class="mb-3">
                                    <label for="name" class="form-label">Name</label>
                                    <input type="text" class="form-control" id="name" name="name" required>
                                </div>
                                <div class="mb-3">
                                    <label for="role" class="form-label">Role</label>
                                    <input type="text" class="form-control" id="role" name="role" required>
                                </div>
                                <div class="mb-3">
                                    <label for="thumbnail_url" class="form-label">Thumbnail URL</label>
                                    <input type="text" class="form-control" id="thumbnail_url" name="thumbnail_url"
                                        required>
                                </div>
                                <div class="mb-3">
                                    <label for="video_url" class="form-label">Video URL</label>
                                    <input type="text" class="form-control" id="video_url" name="video_url" required>
                                </div>
                                <button type="submit" class="btn btn-success">Add Testimonial</button>
                            </form>
                        </div>
                    </div>

                    <!-- Testimonials Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Testimonials List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="testimonialTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Name</th>
                                            <th>Role</th>
                                            <th>Thumbnail</th>
                                            <th>Video</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php foreach ($testimonials as $testimonial): ?>
                                            <tr>
                                                <td><?php echo $testimonial['id']; ?></td>
                                                <td><?php echo $testimonial['name']; ?></td>
                                                <td><?php echo $testimonial['role']; ?></td>
                                                <td><img src="<?php echo $testimonial['thumbnail_url']; ?>" alt="Thumbnail"
                                                        width="100">
                                                </td>
                                                <td><a href="<?php echo $testimonial['video_url']; ?>" target="_blank">View
                                                        Video</a>
                                                </td>
                                                <td>
                                                    <button class="edit-testimonial btn btn-sm btn-primary"
                                                        data-id="<?php echo $testimonial['id']; ?>"
                                                        data-name="<?php echo $testimonial['name']; ?>"
                                                        data-role="<?php echo $testimonial['role']; ?>"
                                                        data-thumbnail="<?php echo $testimonial['thumbnail_url']; ?>"
                                                        data-video="<?php echo $testimonial['video_url']; ?>"><i
                                                            class="fa fa-edit"></i></button>
                                                    <button class="delete-testimonial btn btn-sm btn-danger"
                                                        data-id="<?php echo $testimonial['id']; ?>"><i
                                                            class="fa fa-trash"></i></button>
                                                </td>
                                            </tr>
                                        <?php endforeach; ?>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </div>

                    <!-- Edit Testimonial Modal -->
                    <div class="modal fade" id="editTestimonialModal" tabindex="-1"
                        aria-labelledby="editTestimonialModalLabel" aria-hidden="true">
                        <div class="modal-dialog">
                            <div class="modal-content">
                                <div class="modal-header">
                                    <h5 class="modal-title" id="editTestimonialModalLabel">Edit Testimonial</h5>
                                    <button type="button" class="btn-close" data-bs-dismiss="modal"
                                        aria-label="Close"></button>
                                </div>
                                <div class="modal-body">
                                    <form id="editTestimonialForm">
                                        <input type="hidden" id="editTestimonialId" name="id">
                                        <div class="mb-3">
                                            <label for="editName" class="form-label">Name</label>
                                            <input type="text" class="form-control" id="editName" name="name" required>
                                        </div>
                                        <div class="mb-3">
                                            <label for="editRole" class="form-label">Role</label>
                                            <input type="text" class="form-control" id="editRole" name="role" required>
                                        </div>
                                        <div class="mb-3">
                                            <label for="editThumbnailUrl" class="form-label">Thumbnail URL</label>
                                            <input type="text" class="form-control" id="editThumbnailUrl"
                                                name="thumbnail_url" required>
                                        </div>
                                        <div class="mb-3">
                                            <label for="editVideoUrl" class="form-label">Video URL</label>
                                            <input type="text" class="form-control" id="editVideoUrl" name="video_url"
                                                required>
                                        </div>
                                        <button type="submit" class="btn btn-primary">Update Testimonial</button>
                                    </form>
                                </div>
                            </div>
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

    <script>
        $(document).ready(function () {
            $('#testimonialTable').DataTable();

            // Add Testimonial
            $('#testimonialForm').on('submit', function (event) {
                event.preventDefault();
                const formData = $(this).serialize();
                $.ajax({
                    url: '<?php echo base_url("admin/add_testimonial"); ?>',
                    type: 'POST',
                    data: formData,
                    success: function (response) {
                        Swal.fire('Success', 'Testimonial added successfully!', 'success').then(() => location.reload());
                    }
                });
            });

            // Delete Testimonial
            $(document).on('click', '.delete-testimonial', function () {
                const testimonialId = $(this).data('id');
                Swal.fire({
                    title: 'Are you sure?',
                    text: 'This will delete the testimonial!',
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, delete it!'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?php echo base_url("admin/delete_testimonial"); ?>/' + testimonialId,
                            type: 'POST',
                            success: function () {
                                Swal.fire('Deleted!', 'Testimonial has been deleted.', 'success').then(() => location.reload());
                            }
                        });
                    }
                });
            });
        });
        $(document).ready(function () {
            // Open Edit Modal and populate data
            $(document).on('click', '.edit-testimonial', function () {
                const id = $(this).data('id');
                const name = $(this).data('name');
                const role = $(this).data('role');
                const thumbnailUrl = $(this).data('thumbnail');
                const videoUrl = $(this).data('video');

                $('#editTestimonialId').val(id);
                $('#editName').val(name);
                $('#editRole').val(role);
                $('#editThumbnailUrl').val(thumbnailUrl);
                $('#editVideoUrl').val(videoUrl);

                $('#editTestimonialModal').modal('show');
            });

            // Handle Edit Form Submission
            $('#editTestimonialForm').on('submit', function (event) {
                event.preventDefault();
                const formData = $(this).serialize();

                $.ajax({
                    url: '<?php echo base_url("admin/update_testimonial"); ?>',
                    type: 'POST',
                    data: formData,
                    success: function (response) {
                        const result = JSON.parse(response);
                        if (result.status === 'success') {
                            Swal.fire('Updated!', 'Testimonial updated successfully!', 'success').then(() => location.reload());
                        } else {
                            Swal.fire('Error!', 'An error occurred while updating.', 'error');
                        }
                    }
                });
            });
        });

    </script>

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>