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
                    <h1 class="h3 mb-2 text-gray-800">Completed projects</h1>
                    <p class="mb-4">Below is the list of all the complete project.</p>

                    <!-- DataTable to Display Records -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Completed Projects</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="projectsTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Project Name</th>
                                            <th>Start Date</th>
                                            <th>End Date</th>
                                            <th>Status</th>
                                            <th>Price</th>
                                            <th>Payment mode</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php foreach ($projects as $project): ?>
                                            <tr>
                                                <td><?php echo $project['id']; ?></td>
                                                <td><?php echo $project['project_name']; ?></td>
                                                <td><?php echo $project['project_start_date']; ?></td>
                                                <td><?php echo $project['project_end_date']; ?></td>
                                                <td><?php echo $project['project_status']; ?></td>
                                                <td>₹<?php echo number_format($project['project_price'], 0, '.', ','); ?></td>
                                                <td><?php echo $project['mode_of_payment'] ?></td>
                                                <td>
                                                    <button class="delete-project btn btn-sm btn-danger delete-btn mr-1"
                                                        data-id="<?= $project['id'] ?>" title="Delete Project">
                                                        <i class="fa fa-trash"></i>
                                                    </button>
                                                    <!-- Edit Icon -->
                                                    <a href="javascript:void(0);" class="edit-project btn btn-sm btn-warning"
                                                        data-id="<?= $project['id']; ?>" title="Edit Project">
                                                        <i class="fa fa-edit"></i>
                                                    </a>
                                                </td>
                                            </tr>
                                        <?php endforeach; ?>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Edit Project Modal -->
                <div class="modal fade" id="editProjectModal" tabindex="-1" role="dialog"
                    aria-labelledby="editProjectModalLabel" aria-hidden="true">
                    <div class="modal-dialog" role="document">
                        <div class="modal-content">
                            <form id="editProjectForm" action="<?= base_url('admin/update_project_order'); ?>"
                                method="post" enctype="multipart/form-data">
                                <div class="modal-header">
                                    <h5 class="modal-title" id="editProjectModalLabel">Edit Project</h5>
                                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                                        <span aria-hidden="true">&times;</span>
                                    </button>
                                </div>
                                <div class="modal-body">
                                    <input type="hidden" name="project_id" id="editProjectId">
                                    <div class="form-group">
                                        <label for="editProjectName">Project Name</label>
                                        <input type="text" class="form-control" name="project_name" id="editProjectName"
                                            required>
                                    </div>
                                    <div class="form-group">
                                        <label for="editProjectPurpose">Project Purpose</label>
                                        <input type="text" class="form-control" name="project_purpose"
                                            id="editProjectPurpose" required>
                                    </div>
                                    <div class="form-group">
                                        <label for="editProjectStatus">Project Status</label>
                                        <select class="form-control" name="project_status" id="editProjectStatus"
                                            required>
                                            <option value="" disabled selected>Select</option>
                                            <option value="pending">Pending</option>
                                            <option value="success">Success</option>
                                            <option value="hold">Hold</option>
                                        </select>
                                    </div>

                                    <div class="form-group">
                                        <label for="editHoldNote">Hold Note</label>
                                        <input type="text" class="form-control" name="hold_note" id="editHoldNote">
                                    </div>
                                    <div class="form-group">
                                        <label for="editProjectStartDate">Project Start Date</label>
                                        <input type="date" class="form-control" name="project_start_date"
                                            id="editProjectStartDate" required>
                                    </div>
                                    <div class="form-group">
                                        <label for="editProjectEndDate">Project End Date</label>
                                        <input type="date" class="form-control" name="project_end_date"
                                            id="editProjectEndDate" required>
                                    </div>
                                    <div class="form-group">
                                        <label for="editProjectPrice">Project Price</label>
                                        <div class="input-group">
                                            <div class="input-group-prepend">
                                                <span class="input-group-text">₹</span>
                                            </div>
                                            <input type="text" class="form-control" id="editProjectPrice_display"
                                                placeholder="Enter amount (e.g., 1,00,000)" autocomplete="off">
                                            <input type="hidden" name="project_price" id="editProjectPrice" required>
                                        </div>
                                        <small class="form-text text-muted">Amount will be formatted automatically</small>
                                    </div>
                                    <div class="form-group">
                                        <label for="editModeOfPayment">Mode of Payment</label>
                                        <input type="text" class="form-control" name="mode_of_payment"
                                            id="editModeOfPayment" required>
                                    </div>
                                    <div class="form-group">
                                        <label for="editCustomPaymentMethod">Custom Payment Method</label>
                                        <input type="text" class="form-control" name="custom_payment_method"
                                            id="editCustomPaymentMethod">
                                    </div>
                                    <div class="form-group">
                                        <label for="editPaymentStructure">Payment Structure</label>
                                        <input type="text" class="form-control" name="payment_structure"
                                            id="editPaymentStructure" required>
                                    </div>
                                    <div class="form-group">
                                        <div class="custom-control custom-switch">
                                            <input type="hidden" name="gst_applicable" value="0">
                                            <input type="checkbox" class="custom-control-input" id="editGstApplicable" name="gst_applicable" value="1" checked>
                                            <label class="custom-control-label" for="editGstApplicable">Collect 18% GST on this project's payments</label>
                                        </div>
                                    </div>
                                </div>
                                <div class="modal-footer">
                                    <button type="button" class="btn btn-secondary" data-dismiss="modal">Close</button>
                                    <button type="submit" class="btn btn-primary">Save changes</button>
                                </div>
                            </form>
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

    <script>
        $(document).on('click', '.delete-project', function () {
            const projectId = $(this).data('id');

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
                        url: '<?= site_url("admin/delete_project_order") ?>/' + projectId,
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

    <script>
        $(document).ready(function () {
            $('.edit-project').on('click', function () {
                var projectId = $(this).data('id');

                // Fetch project details
                $.ajax({
                    url: '<?= base_url('admin/get_project/'); ?>' + projectId,
                    method: 'GET',
                    dataType: 'json',
                    success: function (data) {
                        // Populate modal fields with project data
                        $('#editProjectId').val(data.id);
                        $('#editCitizen').val(data.citizen);
                        $('#editProjectName').val(data.project_name);
                        $('#editProjectPurpose').val(data.project_purpose);
                        $('#editProjectStatus').val(data.project_status);
                        $('#editHoldNote').val(data.hold_note);
                        $('#editProjectStartDate').val(data.project_start_date);
                        $('#editProjectEndDate').val(data.project_end_date);
                        $('#editProjectPrice').val(data.project_price);
                        $('#editProjectPrice_display').val(formatIndianRupee(data.project_price));
                        $('#editModeOfPayment').val(data.mode_of_payment);
                        $('#editCustomPaymentMethod').val(data.custom_payment_method);
                        $('#editPaymentStructure').val(data.payment_structure);
                        $('#editGstApplicable').prop('checked', parseInt(data.gst_applicable, 10) !== 0);

                        // Show modal
                        $('#editProjectModal').modal('show');
                    }
                });
            });
        });

        // Indian Rupee formatting functions
        function formatIndianRupee(amount) {
            if (!amount || isNaN(amount)) return '';

            // Convert to number and format with Indian comma system
            const num = parseFloat(amount);
            return num.toLocaleString('en-IN');
        }

        // Format project price input (Edit form)
        $('#editProjectPrice_display').on('input', function() {
            let value = $(this).val().replace(/,/g, ''); // Remove existing commas

            if (value && !isNaN(value)) {
                const formatted = formatIndianRupee(value);
                $(this).val(formatted);
                $('#editProjectPrice').val(value); // Store raw number in hidden field
            } else {
                $('#editProjectPrice').val('');
            }
        });
    </script>

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

</body>

</html>