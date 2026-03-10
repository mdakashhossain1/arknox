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

    <!-- SweetAlert2 -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <?php $this->load->view('admin/adminheadertop.php'); ?>

    <style>
        .profile-img {
            width: 40px;
            height: 40px;
            border-radius: 50%;
            object-fit: cover;
        }
        .kyc-status {
            font-size: 0.8rem;
            padding: 0.25rem 0.5rem;
            border-radius: 0.25rem;
        }
        .kyc-complete {
            background-color: #d4edda;
            color: #155724;
            border: 1px solid #c3e6cb;
        }
        .kyc-incomplete {
            background-color: #f8d7da;
            color: #721c24;
            border: 1px solid #f5c6cb;
        }
        .login-type-icon {
            font-size: 1.2rem;
            margin-right: 0.25rem;
        }
        .google-login {
            color: #db4437;
        }
        .email-login {
            color: #007bff;
        }
        .btn-disabled-custom {
            opacity: 0.5;
            cursor: not-allowed;
            pointer-events: none;
        }
        .table td {
            vertical-align: middle;
        }
        .user-info {
            display: flex;
            align-items: center;
        }
        .user-details {
            margin-left: 0.5rem;
        }
        .user-name {
            font-weight: 600;
            margin-bottom: 0.1rem;
        }
        .user-meta {
            font-size: 0.8rem;
            color: #6c757d;
        }
        .file-remove-btn {
            font-size: 0.75rem;
            padding: 0.25rem 0.5rem;
            border-radius: 0.25rem;
        }
        .file-status-removed {
            color: #dc3545;
            font-style: italic;
        }
        .file-status-current {
            color: #28a745;
        }
        .document-preview-card {
            border: 1px solid #dee2e6;
            border-radius: 0.375rem;
            overflow: hidden;
            transition: box-shadow 0.15s ease-in-out;
        }
        .document-preview-card:hover {
            box-shadow: 0 0.125rem 0.25rem rgba(0, 0, 0, 0.075);
        }
        .document-icon-container {
            background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
        }
        .kyc-document-actions {
            margin-top: 5px;
        }
        .kyc-document-actions .btn {
            font-size: 0.75rem;
            padding: 0.25rem 0.5rem;
        }
        .kyc-status-container {
            min-height: 60px;
            display: flex;
            flex-direction: column;
            justify-content: center;
        }
        #kyc_standalone_actions .alert-info {
            border-left: 4px solid #17a2b8;
            background-color: #f8f9fa;
        }
        #kyc_standalone_actions .alert-warning {
            border-left: 4px solid #dc3545;
        }
        #kyc_standalone_actions .btn-group .btn {
            transition: all 0.3s ease;
        }
        #kyc_standalone_actions .btn-outline-primary:hover {
            transform: translateY(-1px);
            box-shadow: 0 3px 10px rgba(0, 123, 255, 0.3);
        }
        #kyc_standalone_actions .btn-outline-success:hover {
            transform: translateY(-1px);
            box-shadow: 0 3px 10px rgba(40, 167, 69, 0.3);
        }
        #kyc_standalone_actions .btn-danger {
            background: linear-gradient(45deg, #dc3545, #c82333);
            border: none;
            transition: all 0.3s ease;
        }
        #kyc_standalone_actions .btn-danger:hover {
            transform: translateY(-1px);
            box-shadow: 0 3px 10px rgba(220, 53, 69, 0.3);
        }
    </style>
</head>

<body id="page-top">

    <!-- Page Wrapper -->
    <div id="wrapper">

        <!-- Sidebar -->
        <?php $this->load->view('admin/sidebar'); ?>
        <!-- End of Sidebar -->

        <!-- Content Wrapper -->
        <div id="content-wrapper" class="d-flex flex-column">

            <!-- Main Content -->
            <div id="content">

                <!-- Topbar -->
                <?php $this->load->view('admin/topnav'); ?>
                <!-- End of Topbar -->

                <!-- Begin Page Content -->
                <div class="container-fluid">

                    <!-- Page Heading -->
                    <h1 class="h3 mb-2 text-gray-800">Users List</h1>
                    <p class="mb-4">See all the users data</p>

                    <!-- DataTales Example -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Users Data</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table class="table table-bordered" id="dataTable" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>User Info</th>
                                            <th>Contact</th>
                                            <th>Personal Details</th>
                                            <th>KYC Status</th>
                                            <th>Login Type</th>
                                            <th>Created At</th>
                                            <th>Action</th>
                                        </tr>
                                    </thead>
                                    <tfoot>
                                        <tr>
                                            <th>ID</th>
                                            <th>User Info</th>
                                            <th>Contact</th>
                                            <th>Personal Details</th>
                                            <th>KYC Status</th>
                                            <th>Login Type</th>
                                            <th>Created At</th>
                                            <th>Action</th>
                                        </tr>
                                    </tfoot>
                                    <tbody>
                                        <?php if (!empty($users)): ?>
                                            <?php foreach ($users as $user): ?>
                                                <?php
                                                // Check KYC completion status
                                                $kyc_complete = !empty($user->gender) && !empty($user->dob) &&
                                                               !empty($user->citizenship) && !empty($user->kyc_document);
                                                ?>
                                                <tr>
                                                    <!-- ID -->
                                                    <th><?php echo htmlspecialchars($user->id) ?></th>

                                                    <!-- User Info (Profile Picture, Name, Username, Email) -->
                                                    <td>
                                                        <div class="user-info">
                                                            <?php if (!empty($user->profile_picture)): ?>
                                                                <img src="<?php echo base_url('uploads/profile_pictures/' . $user->profile_picture); ?>"
                                                                     alt="Profile" class="profile-img">
                                                            <?php else: ?>
                                                                <div class="profile-img bg-secondary d-flex align-items-center justify-content-center text-white">
                                                                    <i class="fas fa-user"></i>
                                                                </div>
                                                            <?php endif; ?>
                                                            <div class="user-details">
                                                                <div class="user-name">
                                                                    <?php echo htmlspecialchars($user->first_name . ' ' . $user->last_name); ?>
                                                                </div>
                                                                <div class="user-meta">
                                                                    @<?php echo htmlspecialchars($user->username); ?>
                                                                </div>
                                                                <div class="user-meta">
                                                                    <?php echo htmlspecialchars($user->email); ?>
                                                                </div>
                                                            </div>
                                                        </div>
                                                    </td>

                                                    <!-- Contact (Phone, Alternative Phone, Address) -->
                                                    <td>
                                                        <div class="contact-info">
                                                            <div><strong>Phone:</strong>
                                                                <?php echo !empty($user->phone) ? htmlspecialchars($user->phone) : '<span class="text-muted">Not provided</span>'; ?>
                                                            </div>
                                                            <?php if (!empty($user->alternate_phone)): ?>
                                                                <div><strong>Alt Phone:</strong>
                                                                    <?php echo htmlspecialchars($user->alternate_phone); ?>
                                                                </div>
                                                            <?php endif; ?>
                                                            <div><strong>Address:</strong>
                                                                <?php echo !empty($user->address) ? htmlspecialchars($user->address) : '<span class="text-muted">Not provided</span>'; ?>
                                                            </div>
                                                        </div>
                                                    </td>

                                                    <!-- Personal Details (Gender, DOB, Citizenship) -->
                                                    <td>
                                                        <div class="personal-info">
                                                            <div><strong>Gender:</strong>
                                                                <?php echo !empty($user->gender) ? htmlspecialchars($user->gender) : '<span class="text-muted">Not provided</span>'; ?>
                                                            </div>
                                                            <div><strong>DOB:</strong>
                                                                <?php echo !empty($user->dob) ? htmlspecialchars($user->dob) : '<span class="text-muted">Not provided</span>'; ?>
                                                            </div>
                                                            <div><strong>Citizenship:</strong>
                                                                <?php echo !empty($user->citizenship) ? htmlspecialchars($user->citizenship) : '<span class="text-muted">Not provided</span>'; ?>
                                                            </div>
                                                        </div>
                                                    </td>

                                                    <!-- KYC Status -->
                                                    <td>
                                                        <div class="kyc-status-container">
                                                            <div class="kyc-status <?php echo $kyc_complete ? 'kyc-complete' : 'kyc-incomplete'; ?>">
                                                                <?php if ($kyc_complete): ?>
                                                                    <i class="fas fa-check-circle"></i> Complete
                                                                <?php else: ?>
                                                                    <i class="fas fa-exclamation-triangle"></i> Incomplete
                                                                <?php endif; ?>
                                                            </div>
                                                        <?php if (!empty($user->kyc_document)): ?>
                                                            <div class="mt-1">
                                                                <small class="text-success">
                                                                    <i class="fas fa-file-alt"></i> Document uploaded
                                                                </small>
                                                            </div>
                                                        <?php else: ?>
                                                            <div class="mt-1">
                                                                <small class="text-danger">
                                                                    <i class="fas fa-file-times"></i> No document
                                                                </small>
                                                            </div>
                                                        <?php endif; ?>
                                                        </div>
                                                    </td>

                                                    <!-- Login Type -->
                                                    <td class="text-center">
                                                        <?php if (!empty($user->google_id) || !empty($user->oauth_uid)): ?>
                                                            <div class="login-type-icon google-login" title="Google Login">
                                                                <i class="fab fa-google"></i>
                                                            </div>
                                                            <small class="text-muted">Google</small>
                                                        <?php else: ?>
                                                            <div class="login-type-icon email-login" title="Email Login">
                                                                <i class="fas fa-envelope"></i>
                                                            </div>
                                                            <small class="text-muted">Email</small>
                                                        <?php endif; ?>
                                                    </td>

                                                    <!-- Created At -->
                                                    <td>
                                                        <?php echo htmlspecialchars(date('Y-m-d', strtotime($user->created_at))); ?>
                                                        <br>
                                                        <small class="text-muted">
                                                            <?php echo htmlspecialchars(date('H:i', strtotime($user->created_at))); ?>
                                                        </small>
                                                    </td>

                                                    <!-- Action Column with Message Icon -->
                                                    <td class="text-center">
                                                        <div class="d-flex justify-content-center align-items-center flex-wrap">

                                                            <!-- Send Message -->
                                                            <a href="<?php echo site_url('admin/view_message?username=' . urlencode($user->username) . '&email=' . urlencode($user->email) . '&name=' . urlencode($user->first_name . ' ' . $user->last_name) . '&id=' . urlencode($user->id)); ?>"
                                                                title="Send Message" class="btn btn-sm btn-outline-primary m-1">
                                                                <i class="fas fa-envelope"></i>
                                                            </a>

                                                            <!-- Edit User -->
                                                            <button onclick="editUser(<?php echo $user->id; ?>)"
                                                                title="Edit User" class="btn btn-sm btn-outline-warning m-1">
                                                                <i class="fas fa-edit"></i>
                                                            </button>

                                                            <!-- Delete User -->
                                                            <button onclick="deleteUser(<?php echo $user->id; ?>, '<?php echo htmlspecialchars($user->first_name . ' ' . $user->last_name); ?>')"
                                                                title="Delete User" class="btn btn-sm btn-outline-danger m-1">
                                                                <i class="fas fa-trash"></i>
                                                            </button>

                                                            <!-- Start Project -->
                                                            <a href="<?php echo site_url('admin/startnew?user_id=' . $user->id); ?>"
                                                                title="<?php echo $kyc_complete ? 'Start Project' : 'KYC Required - Cannot start project'; ?>"
                                                                class="btn btn-sm btn-outline-success m-1 <?php echo $kyc_complete ? '' : 'btn-disabled-custom'; ?>">
                                                                <i class="fas fa-rocket"></i>
                                                            </a>

                                                        </div>
                                                    </td>

                                                </tr>
                                            <?php endforeach; ?>
                                        <?php else: ?>
                                            <tr>
                                                <td colspan="8" class="text-center">No users found.</td>
                                            </tr>
                                        <?php endif; ?>
                                    </tbody>
                                </table>

                            </div>
                        </div>
                    </div>

                </div>
                <!-- /.container-fluid -->

            </div>
            <!-- End of Main Content -->

            <!-- Footer -->
            <?php $this->load->view('admin/footer'); ?>
            <!-- End of Footer -->

        </div>
        <!-- End of Content Wrapper -->

    </div>
    <!-- End of Page Wrapper -->

    <!-- Edit User Modal -->
    <div class="modal fade" id="editUserModal" tabindex="-1" role="dialog" aria-labelledby="editUserModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg" role="document">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title" id="editUserModalLabel">Edit User Details</h5>
                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
                <form id="editUserForm" enctype="multipart/form-data">
                    <div class="modal-body">
                        <div class="row">
                            <!-- Basic Information -->
                            <div class="col-md-6">
                                <h6 class="text-primary mb-3">Basic Information</h6>
                                <div class="form-group">
                                    <label for="edit_first_name">First Name</label>
                                    <input type="text" class="form-control" id="edit_first_name" name="first_name" required>
                                </div>
                                <div class="form-group">
                                    <label for="edit_last_name">Last Name</label>
                                    <input type="text" class="form-control" id="edit_last_name" name="last_name" required>
                                </div>
                                <div class="form-group">
                                    <label for="edit_username">Username</label>
                                    <input type="text" class="form-control" id="edit_username" name="username" required>
                                </div>
                                <div class="form-group">
                                    <label for="edit_email">Email</label>
                                    <input type="email" class="form-control" id="edit_email" name="email" required>
                                </div>
                            </div>

                            <!-- Contact Information -->
                            <div class="col-md-6">
                                <h6 class="text-primary mb-3">Contact Information</h6>
                                <div class="form-group">
                                    <label for="edit_phone">Phone</label>
                                    <input type="text" class="form-control" id="edit_phone" name="phone">
                                </div>
                                <div class="form-group">
                                    <label for="edit_alternate_phone">Alternate Phone</label>
                                    <input type="text" class="form-control" id="edit_alternate_phone" name="alternate_phone">
                                </div>
                                <div class="form-group">
                                    <label for="edit_address">Address</label>
                                    <textarea class="form-control" id="edit_address" name="address" rows="3"></textarea>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <!-- Personal Details -->
                            <div class="col-md-6">
                                <h6 class="text-primary mb-3">Personal Details</h6>
                                <div class="form-group">
                                    <label for="edit_gender">Gender</label>
                                    <select class="form-control" id="edit_gender" name="gender">
                                        <option value="">Select Gender</option>
                                        <option value="Male">Male</option>
                                        <option value="Female">Female</option>
                                        <option value="Other">Other</option>
                                    </select>
                                </div>
                                <div class="form-group">
                                    <label for="edit_dob">Date of Birth</label>
                                    <input type="date" class="form-control" id="edit_dob" name="dob">
                                </div>
                                <div class="form-group">
                                    <label for="edit_citizenship">Citizenship</label>
                                    <input type="text" class="form-control" id="edit_citizenship" name="citizenship">
                                </div>
                            </div>

                            <!-- Account Settings -->
                            <div class="col-md-6">
                                <h6 class="text-primary mb-3">Account Settings</h6>
                                <div class="form-group">
                                    <div class="card border-info">
                                        <div class="card-body">
                                            <div class="custom-control custom-switch">
                                                <input type="checkbox" class="custom-control-input" id="edit_profile_locked" name="profile_locked" value="1">
                                                <label class="custom-control-label" for="edit_profile_locked">
                                                    <strong>Lock Profile</strong>
                                                </label>
                                            </div>
                                            <small class="form-text text-muted mt-2">
                                                <i class="fas fa-info-circle"></i> When enabled, the user's profile will be locked and they won't be able to edit their information.
                                            </small>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <!-- File Uploads -->
                            <div class="col-md-6">
                                <h6 class="text-primary mb-3">Documents & Images</h6>

                                <!-- Profile Picture Section -->
                                <div class="form-group">
                                    <label for="edit_profile_picture">Profile Picture</label>
                                    <input type="file" class="form-control-file" id="edit_profile_picture" name="profile_picture" accept="image/*">
                                    <div class="mt-2">
                                        <small class="form-text text-muted">Current: <span id="current_profile_picture">None</span></small>

                                        <!-- Profile Picture Preview -->
                                        <div id="profile_picture_preview" style="display: none;" class="mt-2">
                                            <div class="document-preview-card" style="max-width: 300px;">
                                                <img id="profile_picture_img" src="" alt="Profile Picture" class="card-img-top" style="height: 200px; object-fit: cover;">
                                                <div class="card-body p-2">
                                                    <div class="d-flex justify-content-between align-items-center">
                                                        <small class="text-muted" id="profile_picture_name"></small>
                                                        <div>
                                                            <a id="profile_picture_view" href="" target="_blank" class="btn btn-sm btn-outline-info mr-1" title="View Full Size">
                                                                <i class="fas fa-eye"></i>
                                                            </a>
                                                            <a id="profile_picture_download" href="" download class="btn btn-sm btn-outline-primary mr-1" title="Download">
                                                                <i class="fas fa-download"></i>
                                                            </a>
                                                            <button type="button" class="btn btn-sm btn-outline-danger" onclick="removeProfilePicture()" title="Remove">
                                                                <i class="fas fa-trash"></i>
                                                            </button>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <div id="profile_picture_actions" style="display: none;" class="mt-1">
                                            <button type="button" class="btn btn-sm btn-danger file-remove-btn" onclick="removeProfilePicture()">
                                                <i class="fas fa-trash"></i> Remove Profile Picture
                                            </button>
                                        </div>
                                    </div>
                                </div>

                                <!-- KYC Document Section -->
                                <div class="form-group">
                                    <label for="edit_kyc_document">KYC Document</label>
                                    <input type="file" class="form-control-file" id="edit_kyc_document" name="kyc_document" accept=".pdf,.jpg,.jpeg,.png,.doc,.docx">
                                    <div class="mt-2">
                                        <small class="form-text text-muted">Current: <span id="current_kyc_document">None</span></small>

                                        <!-- KYC Document Preview -->
                                        <div id="kyc_document_preview" style="display: none;" class="mt-2">
                                            <div class="document-preview-card" style="max-width: 300px;">
                                                <div id="kyc_document_content">
                                                    <!-- Content will be populated by JavaScript -->
                                                </div>
                                                <div class="card-body p-2">
                                                    <div class="d-flex justify-content-between align-items-center">
                                                        <small class="text-muted" id="kyc_document_name"></small>
                                                        <div>
                                                            <a id="kyc_document_view" href="" target="_blank" class="btn btn-sm btn-outline-info mr-1" title="View Document">
                                                                <i class="fas fa-eye"></i>
                                                            </a>
                                                            <a id="kyc_document_download" href="" download class="btn btn-sm btn-outline-primary mr-1" title="Download">
                                                                <i class="fas fa-download"></i>
                                                            </a>
                                                            <button type="button" class="btn btn-sm btn-outline-danger" onclick="removeKycDocument()" title="Remove">
                                                                <i class="fas fa-trash"></i>
                                                            </button>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <div id="kyc_document_actions" style="display: none;" class="mt-1">
                                            <button type="button" class="btn btn-sm btn-danger file-remove-btn" onclick="removeKycDocument()">
                                                <i class="fas fa-trash"></i> Remove KYC Document
                                            </button>
                                        </div>

                                        <!-- KYC Document Actions -->
                                        <div id="kyc_standalone_actions" style="display: none;" class="mt-2">
                                            <div class="btn-group" role="group">
                                                <a id="kyc_standalone_view" href="" target="_blank" class="btn btn-sm btn-outline-info" title="View Document">
                                                    <i class="fas fa-eye"></i>
                                                </a>
                                                <a id="kyc_standalone_download" href="" download class="btn btn-sm btn-outline-primary" title="Download">
                                                    <i class="fas fa-download"></i>
                                                </a>
                                                <button type="button" class="btn btn-sm btn-outline-danger" onclick="deleteKycDocumentFromModal()" title="Delete Document">
                                                    <i class="fas fa-trash"></i>
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                </div>

                                <!-- Hidden fields to track file removals -->
                                <input type="hidden" id="remove_profile_picture" name="remove_profile_picture" value="0">
                                <input type="hidden" id="remove_kyc_document" name="remove_kyc_document" value="0">
                            </div>
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button type="button" class="btn btn-secondary" data-dismiss="modal">Cancel</button>
                        <button type="submit" class="btn btn-primary">Update User</button>
                    </div>
                </form>
            </div>
        </div>
    </div>

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>

    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/datatables-demo.js"></script>

    <script>
        $(document).ready(function () {
            $('#dataTable').DataTable();
        });

        let currentUserId = null;

        // Function to edit user
        function editUser(userId) {
            currentUserId = userId;

            // Fetch user details
            $.ajax({
                url: '<?php echo base_url("admin/get_user_details"); ?>/' + userId,
                type: 'GET',
                dataType: 'json',
                success: function(response) {
                    if (response.status === 'success') {
                        const user = response.user;

                        // Populate form fields
                        $('#edit_first_name').val(user.first_name || '');
                        $('#edit_last_name').val(user.last_name || '');
                        $('#edit_username').val(user.username || '');
                        $('#edit_email').val(user.email || '');
                        $('#edit_phone').val(user.phone || '');
                        $('#edit_alternate_phone').val(user.alternate_phone || '');
                        $('#edit_address').val(user.address || '');
                        $('#edit_gender').val(user.gender || '');
                        $('#edit_dob').val(user.dob || '');
                        $('#edit_citizenship').val(user.citizenship || '');

                        // Set profile locked checkbox
                        if (user.profile_locked == 1) {
                            $('#edit_profile_locked').prop('checked', true);
                        } else {
                            $('#edit_profile_locked').prop('checked', false);
                        }

                        // Update current file info and show/hide remove buttons
                        if (user.profile_picture && user.profile_picture !== '') {
                            $('#current_profile_picture').text(user.profile_picture).removeClass('file-status-removed').addClass('file-status-current');

                            // Show profile picture preview
                            const profilePicUrl = '<?php echo base_url("uploads/profile_pictures/"); ?>' + user.profile_picture;
                            $('#profile_picture_img').attr('src', profilePicUrl);
                            $('#profile_picture_name').text(user.profile_picture);
                            $('#profile_picture_download').attr('href', profilePicUrl);
                            $('#profile_picture_preview').show();
                            $('#profile_picture_actions').hide(); // Hide old actions, use new ones in preview
                        } else {
                            $('#current_profile_picture').text('None').removeClass('file-status-current file-status-removed');
                            $('#profile_picture_preview').hide();
                            $('#profile_picture_actions').hide();
                        }

                        // Handle KYC document display
                        if (user.kyc_document && user.kyc_document !== '') {
                            $('#current_kyc_document').text(user.kyc_document).removeClass('file-status-removed').addClass('file-status-current');

                            // Show KYC document preview
                            const kycDocUrl = '<?php echo base_url("uploads/kyc_documents/"); ?>' + user.kyc_document;
                            const fileExtension = user.kyc_document.split('.').pop().toLowerCase();

                            $('#kyc_document_name').text(user.kyc_document);
                            $('#kyc_document_view').attr('href', kycDocUrl);
                            $('#kyc_document_download').attr('href', kycDocUrl);

                            // Generate preview based on file type
                            let previewContent = '';
                            if (['jpg', 'jpeg', 'png', 'gif'].includes(fileExtension)) {
                                previewContent = '<img src="' + kycDocUrl + '" alt="KYC Document" class="card-img-top" style="height: 200px; object-fit: cover;">';
                            } else if (fileExtension === 'pdf') {
                                previewContent = '<div class="card-img-top document-icon-container d-flex align-items-center justify-content-center" style="height: 200px;"><i class="fas fa-file-pdf fa-4x text-danger"></i><div class="ml-3 text-center"><strong>PDF Document</strong><br><small class="text-muted">Click download to view</small></div></div>';
                            } else if (['doc', 'docx'].includes(fileExtension)) {
                                previewContent = '<div class="card-img-top document-icon-container d-flex align-items-center justify-content-center" style="height: 200px;"><i class="fas fa-file-word fa-4x text-primary"></i><div class="ml-3 text-center"><strong>Word Document</strong><br><small class="text-muted">Click download to view</small></div></div>';
                            } else {
                                previewContent = '<div class="card-img-top document-icon-container d-flex align-items-center justify-content-center" style="height: 200px;"><i class="fas fa-file fa-4x text-secondary"></i><div class="ml-3 text-center"><strong>Document</strong><br><small class="text-muted">Click download to view</small></div></div>';
                            }

                            $('#kyc_document_content').html(previewContent);
                            $('#kyc_document_preview').show();
                            $('#kyc_document_actions').hide(); // Hide old actions, use new ones in preview

                            // Populate standalone actions
                            $('#kyc_standalone_view').attr('href', kycDocUrl);
                            $('#kyc_standalone_download').attr('href', kycDocUrl).attr('download', user.kyc_document);
                            $('#kyc_standalone_actions').show(); // Show standalone actions
                        } else {
                            $('#current_kyc_document').text('None').removeClass('file-status-current file-status-removed');
                            $('#kyc_document_preview').hide();
                            $('#kyc_document_actions').hide();
                            $('#kyc_standalone_actions').hide(); // Hide standalone actions
                        }

                        // Reset removal flags
                        $('#remove_profile_picture').val('0');
                        $('#remove_kyc_document').val('0');

                        // Remove any previous success messages
                        $('#kyc_delete_success').remove();

                        // Show modal
                        $('#editUserModal').modal('show');
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function() {
                    Swal.fire('Error!', 'Failed to fetch user details', 'error');
                }
            });
        }

        // Function to delete user
        function deleteUser(userId, userName) {
            Swal.fire({
                title: 'Are you sure?',
                text: `You want to delete user "${userName}"? This action cannot be undone!`,
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#d33',
                cancelButtonColor: '#3085d6',
                confirmButtonText: 'Yes, delete it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?php echo base_url("admin/delete_user"); ?>/' + userId,
                        type: 'POST',
                        dataType: 'json',
                        success: function(response) {
                            if (response.status === 'success') {
                                Swal.fire('Deleted!', response.message, 'success').then(() => {
                                    location.reload();
                                });
                            } else {
                                Swal.fire('Error!', response.message, 'error');
                            }
                        },
                        error: function() {
                            Swal.fire('Error!', 'Failed to delete user', 'error');
                        }
                    });
                }
            });
        }

        // Function to remove profile picture
        function removeProfilePicture() {
            Swal.fire({
                title: 'Remove Profile Picture?',
                text: 'This will permanently delete the current profile picture.',
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#d33',
                cancelButtonColor: '#3085d6',
                confirmButtonText: 'Yes, remove it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $('#remove_profile_picture').val('1');
                    $('#current_profile_picture').text('Will be removed').removeClass('file-status-current').addClass('file-status-removed');
                    $('#profile_picture_preview').hide();
                    $('#profile_picture_actions').hide();
                    Swal.fire('Marked for Removal', 'Profile picture will be removed when you save changes.', 'success');
                }
            });
        }

        // Function to remove KYC document (from edit modal)
        function removeKycDocument() {
            Swal.fire({
                title: 'Remove KYC Document?',
                text: 'This will permanently delete the current KYC document.',
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#d33',
                cancelButtonColor: '#3085d6',
                confirmButtonText: 'Yes, remove it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $('#remove_kyc_document').val('1');
                    $('#current_kyc_document').text('Will be removed').removeClass('file-status-current').addClass('file-status-removed');
                    $('#kyc_document_preview').hide();
                    $('#kyc_document_actions').hide();
                    Swal.fire('Marked for Removal', 'KYC document will be removed when you save changes.', 'success');
                }
            });
        }

        // Function to delete KYC document from modal
        function deleteKycDocumentFromModal() {
            if (!currentUserId) {
                Swal.fire('Error!', 'No user selected', 'error');
                return;
            }

            Swal.fire({
                title: 'Delete KYC Document?',
                text: 'Are you sure you want to permanently delete this user\'s KYC document? This will unlock their profile for editing.',
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#d33',
                cancelButtonColor: '#3085d6',
                confirmButtonText: 'Yes, delete it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?php echo base_url("admin/delete_kyc_document"); ?>/' + currentUserId,
                        type: 'POST',
                        dataType: 'json',
                        success: function(response) {
                            if (response.status === 'success') {
                                Swal.fire('Deleted!', response.message, 'success').then(() => {
                                    // Update the modal to reflect the deletion
                                    $('#current_kyc_document').text('None').removeClass('file-status-current file-status-removed');
                                    $('#kyc_document_preview').hide();
                                    $('#kyc_document_actions').hide();
                                    $('#kyc_standalone_actions').hide();

                                    // Show success message in modal
                                    $('#kyc_document_preview').after('<div class="alert alert-success mt-2" id="kyc_delete_success"><i class="fas fa-check-circle mr-2"></i>KYC document deleted successfully. User profile is now unlocked.</div>');

                                    // Remove success message after 3 seconds
                                    setTimeout(function() {
                                        $('#kyc_delete_success').fadeOut();
                                    }, 3000);
                                });
                            } else {
                                Swal.fire('Error!', response.message, 'error');
                            }
                        },
                        error: function() {
                            Swal.fire('Error!', 'Failed to delete KYC document', 'error');
                        }
                    });
                }
            });
        }

        // Handle form submission
        $('#editUserForm').on('submit', function(e) {
            e.preventDefault();

            if (!currentUserId) {
                Swal.fire('Error!', 'No user selected', 'error');
                return;
            }

            const formData = new FormData(this);

            $.ajax({
                url: '<?php echo base_url("admin/update_user"); ?>/' + currentUserId,
                type: 'POST',
                data: formData,
                processData: false,
                contentType: false,
                dataType: 'json',
                success: function(response) {
                    if (response.status === 'success') {
                        Swal.fire('Success!', response.message, 'success').then(() => {
                            $('#editUserModal').modal('hide');
                            location.reload();
                        });
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function() {
                    Swal.fire('Error!', 'Failed to update user', 'error');
                }
            });
        });
    </script>

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>


</body>

</html>