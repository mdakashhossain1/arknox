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

    <title>FAQs Management</title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <!-- Custom fonts and styles -->
    <link href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i" rel="stylesheet">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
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
                    <h1 class="h3 mb-2 text-gray-800">FAQs Management</h1>
                    <p class="mb-4">Add and manage FAQs.</p>

                    <!-- FAQ Form -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Add FAQ</h6>
                        </div>
                        <div class="card-body">
                            <form id="faqForm">
                                <div class="mb-3">
                                    <label for="question" class="form-label">Question</label>
                                    <input type="text" class="form-control" id="question" name="question" required>
                                </div>

                                <div class="mb-3">
                                    <label for="answer" class="form-label">Answer</label>
                                    <textarea class="form-control" id="answer" name="answer" rows="4" required></textarea>
                                </div>

                                <button type="submit" class="btn btn-success btn-icon-split">
                                    <span class="icon text-white-50">
                                        <i class="fas fa-check"></i>
                                    </span>
                                    <span class="text">Add FAQ</span>
                                </button>
                            </form>
                        </div>
                    </div>

                    <!-- FAQ DataTable -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">FAQs List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="faqTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Question</th>
                                            <th>Answer</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php foreach ($faqs as $faq): ?>
                                            <tr>
                                                <td><?php echo $faq['id']; ?></td>
                                                <td><?php echo $faq['question']; ?></td>
                                                <td><?php echo $faq['answer']; ?></td>
                                                <td>
                                                    <button class="edit-faq btn btn-sm btn-primary" data-id="<?= $faq['id']; ?>" data-question="<?= $faq['question']; ?>" data-answer="<?= $faq['answer']; ?>"><i class="fa fa-edit"></i></button>
                                                    <button class="delete-faq btn btn-sm btn-danger" data-id="<?= $faq['id']; ?>"><i class="fa fa-trash"></i></button>
                                                </td>
                                            </tr>
                                        <?php endforeach; ?>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Edit FAQ Modal -->
                <div class="modal fade" id="editFaqModal" tabindex="-1" aria-labelledby="editFaqModalLabel" aria-hidden="true">
                    <div class="modal-dialog">
                        <div class="modal-content">
                            <div class="modal-header">
                                <h5 class="modal-title" id="editFaqModalLabel">Edit FAQ</h5>
                                <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
                            </div>
                            <div class="modal-body">
                                <form id="editFaqForm">
                                    <input type="hidden" id="editFaqId" name="id">
                                    <div class="mb-3">
                                        <label for="editQuestion" class="form-label">Question</label>
                                        <input type="text" class="form-control" id="editQuestion" name="question" required>
                                    </div>
                                    <div class="mb-3">
                                        <label for="editAnswer" class="form-label">Answer</label>
                                        <textarea class="form-control" id="editAnswer" name="answer" rows="4" required></textarea>
                                    </div>
                                    <button type="submit" class="btn btn-primary">Update FAQ</button>
                                </form>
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
        $(document).ready(function() {
            $('#faqTable').DataTable();

            // Handle FAQ Form Submission
            $('#faqForm').on('submit', function(event) {
                event.preventDefault();
                const formData = $(this).serialize();

                $.ajax({
                    url: '<?php echo base_url('admin/add_faq'); ?>',
                    type: 'POST',
                    data: formData,
                    success: function(response) {
                        const result = JSON.parse(response);
                        if (result.status === 'success') {
                            Swal.fire('Success', 'FAQ added successfully!', 'success').then(() => location.reload());
                        } else {
                            Swal.fire('Error', result.message, 'error');
                        }
                    }
                });
            });

            // Open Edit Modal and populate data
            $(document).on('click', '.edit-faq', function() {
                const faqId = $(this).data('id');
                const question = $(this).data('question');
                const answer = $(this).data('answer');

                $('#editFaqId').val(faqId);
                $('#editQuestion').val(question);
                $('#editAnswer').val(answer);

                $('#editFaqModal').modal('show');
            });

            // Handle Edit FAQ Form Submission
            $('#editFaqForm').on('submit', function(event) {
                event.preventDefault();
                const formData = $(this).serialize();

                $.ajax({
                    url: '<?php echo base_url("admin/update_faq"); ?>',
                    type: 'POST',
                    data: formData,
                    success: function(response) {
                        const result = JSON.parse(response);
                        if (result.status === 'success') {
                            Swal.fire('Updated!', 'FAQ updated successfully!', 'success').then(() => location.reload());
                        } else {
                            Swal.fire('Error!', result.message, 'error');
                        }
                    }
                });
            });

            // Delete FAQ
            $(document).on('click', '.delete-faq', function() {
                const faqId = $(this).data('id');

                Swal.fire({
                    title: 'Are you sure?',
                    text: 'This will delete the FAQ!',
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, delete it!',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?php echo base_url("admin/delete_faq"); ?>/' + faqId,
                            type: 'POST',
                            success: function(response) {
                                const result = JSON.parse(response);
                                if (result.status === 'success') {
                                    Swal.fire('Deleted!', 'FAQ has been deleted.', 'success').then(() => location.reload());
                                } else {
                                    Swal.fire('Error!', 'An error occurred.', 'error');
                                }
                            }
                        });
                    }
                });
            });
        });
    </script>

        <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>
</body>

</html>
