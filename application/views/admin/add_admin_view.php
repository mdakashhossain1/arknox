<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="Admin Management Page">
    <meta name="author" content="">

    <title>Admin Management</title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Admin Management</h1>
                    <p class="mb-4">Manage admin records, including adding, removing, or updating information.</p>

                    <!-- Add Admin Form -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Add New Admin</h6>
                        </div>
                        <div class="card-body">
                            <form id="addAdminForm">
                                <div class="form-group">
                                    <label for="email">Email</label>
                                    <input type="email" class="form-control" id="email" name="email" required>
                                </div>
                                <div class="form-group">
                                    <label for="username">Username</label>
                                    <input type="text" class="form-control" id="username" name="username" required>
                                </div>
                                <div class="form-group">
                                    <label for="password">Password</label>
                                    <input type="password" class="form-control" id="password" name="password" required>
                                </div>
                                <div class="form-group">
                                    <div class="custom-control custom-checkbox">
                                        <input type="checkbox" class="custom-control-input" id="enable2FAOnCreate" name="enable_2fa">
                                        <label class="custom-control-label" for="enable2FAOnCreate">
                                            <i class="fas fa-shield-alt text-success mr-1"></i>
                                            Enable Two-Factor Authentication for this admin
                                        </label>
                                    </div>
                                    <small class="form-text text-muted">
                                        If enabled, the admin will need to set up Google Authenticator before they can log in.
                                    </small>
                                </div>
                                <button type="submit" class="btn btn-primary">Add Admin</button>
                            </form>
                        </div>
                    </div>

                    <!-- Admin Data Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Admin List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="adminTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Email</th>
                                            <th>Username</th>
                                            <th>2FA Status</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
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

    <!-- 2FA Setup Modal -->
    <div class="modal fade" id="setup2FAModal" tabindex="-1" role="dialog" aria-labelledby="setup2FAModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg" role="document">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title" id="setup2FAModalLabel">
                        <i class="fas fa-shield-alt text-success mr-2"></i>
                        Setup Two-Factor Authentication
                    </h5>
                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
                <div class="modal-body">
                    <div id="setup-step-1">
                        <h6 class="font-weight-bold mb-3">Step 1: Install Google Authenticator</h6>
                        <p class="mb-3">The admin will need to download and install Google Authenticator on their mobile device:</p>
                        <div class="row mb-4">
                            <div class="col-md-6">
                                <a href="https://apps.apple.com/app/google-authenticator/id388497605" target="_blank" class="btn btn-outline-dark btn-block">
                                    <i class="fab fa-apple mr-2"></i>Download for iOS
                                </a>
                            </div>
                            <div class="col-md-6">
                                <a href="https://play.google.com/store/apps/details?id=com.google.android.apps.authenticator2" target="_blank" class="btn btn-outline-success btn-block">
                                    <i class="fab fa-google-play mr-2"></i>Download for Android
                                </a>
                            </div>
                        </div>
                        <button type="button" class="btn btn-primary" onclick="generateAdminQRCode()">
                            <i class="fas fa-qrcode mr-2"></i>Generate QR Code
                        </button>
                    </div>

                    <div id="setup-step-2" style="display: none;">
                        <h6 class="font-weight-bold mb-3">Step 2: QR Code for Admin</h6>
                        <p class="mb-3">Share this QR code with the admin to scan with their Google Authenticator app:</p>

                        <div id="admin-qr-code-container" class="text-center mb-4" style="padding: 20px; border: 2px dashed #dee2e6; border-radius: 10px; background-color: #f8f9fa;">
                            <div id="admin-qr-loading" class="text-center">
                                <i class="fas fa-spinner fa-spin fa-2x text-primary"></i>
                                <p class="mt-2">Generating QR Code...</p>
                            </div>
                            <div id="admin-qr-content" style="display: none;">
                                <img id="admin-qr-image" src="" alt="QR Code" class="img-fluid mb-3" style="max-width: 200px;">
                                <p class="mb-2"><strong>Manual Entry Key:</strong></p>
                                <div id="admin-secret-key" class="mb-3" style="font-family: 'Courier New', monospace; font-size: 1.1rem; background-color: #e9ecef; padding: 10px; border-radius: 5px; word-break: break-all;"></div>
                                <small class="text-muted">If the admin can't scan the QR code, they can manually enter the key above in their authenticator app.</small>
                            </div>
                        </div>

                        <h6 class="font-weight-bold mb-3">Step 3: Verify Setup</h6>
                        <p class="mb-3">Ask the admin to enter the 6-digit code from their authenticator app to complete setup:</p>

                        <div id="admin-verification-alert"></div>

                        <form id="enable-admin-2fa-form">
                            <div class="form-group">
                                <input type="text" class="form-control" id="admin-verification-code"
                                       placeholder="000000" maxlength="6" pattern="[0-9]{6}"
                                       style="font-size: 1.2rem; text-align: center; letter-spacing: 0.3rem;">
                            </div>
                            <button type="submit" class="btn btn-success" id="enable-admin-2fa-btn">
                                <i class="fas fa-check mr-2"></i>Enable 2FA for Admin
                            </button>
                            <button type="button" class="btn btn-secondary ml-2" onclick="cancelAdminSetup()">
                                <i class="fas fa-times mr-2"></i>Cancel
                            </button>
                        </form>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- 2FA Disable Confirmation Modal -->
    <div class="modal fade" id="disable2FAModal" tabindex="-1" role="dialog" aria-labelledby="disable2FAModalLabel" aria-hidden="true">
        <div class="modal-dialog" role="document">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title" id="disable2FAModalLabel">
                        <i class="fas fa-exclamation-triangle text-warning mr-2"></i>
                        Disable Two-Factor Authentication
                    </h5>
                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
                <div class="modal-body">
                    <div class="alert alert-warning" role="alert">
                        <i class="fas fa-exclamation-triangle mr-2"></i>
                        <strong>Warning:</strong> You are about to disable Two-Factor Authentication for this admin. This will make their account less secure.
                    </div>

                    <p>Admin Email: <strong id="disable-admin-email"></strong></p>

                    <div id="disable-admin-alert"></div>

                    <p>Are you sure you want to disable 2FA for this admin?</p>
                </div>
                <div class="modal-footer">
                    <button type="button" class="btn btn-secondary" data-dismiss="modal">
                        <i class="fas fa-times mr-2"></i>Cancel
                    </button>
                    <button type="button" class="btn btn-danger" id="confirm-disable-2fa-btn">
                        <i class="fas fa-shield-alt mr-2"></i>Disable 2FA
                    </button>
                </div>
            </div>
        </div>
    </div>

    <!-- JavaScript imports -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <script>
        $(document).ready(function () {
            // Load the admins table data
            const adminTable = $('#adminTable').DataTable({
                ajax: {
                    url: '<?php echo base_url("Admin/get_admins"); ?>',
                    dataSrc: ''
                },
                columns: [
                    { data: 'id' },
                    { data: 'email' },
                    { data: 'username' },
                    {
                        data: 'is_2fa_enabled',
                        render: function (data, type, row) {
                            if (data == 1) {
                                return '<span class="badge badge-success"><i class="fas fa-shield-alt mr-1"></i>Enabled</span>';
                            } else {
                                return '<span class="badge badge-warning"><i class="fas fa-exclamation-triangle mr-1"></i>Disabled</span>';
                            }
                        }
                    },
                    {
                        data: 'id',
                        render: function (data, type, row) {
                            let actions = `
                                <button class="btn btn-warning btn-sm edit-btn" data-id="${data}" data-email="${row.email}" data-username="${row.username}">
                                    <i class="fas fa-edit mr-1"></i>Edit
                                </button>
                                <button class="btn btn-danger btn-sm delete-btn" data-id="${data}">
                                    <i class="fas fa-trash mr-1"></i>Delete
                                </button>`;

                            // Add 2FA management buttons
                            if (row.is_2fa_enabled == 1) {
                                actions += `
                                    <button class="btn btn-secondary btn-sm disable-2fa-btn ml-1" data-id="${data}" data-email="${row.email}">
                                        <i class="fas fa-shield-alt mr-1"></i>Disable 2FA
                                    </button>`;
                            } else {
                                actions += `
                                    <button class="btn btn-success btn-sm enable-2fa-btn ml-1" data-id="${data}" data-email="${row.email}">
                                        <i class="fas fa-shield-alt mr-1"></i>Enable 2FA
                                    </button>`;
                            }

                            return actions;
                        }
                    }
                ]
            });

            // Handle form submission to add a new admin
            $('#addAdminForm').on('submit', function (e) {
                e.preventDefault();
                $.ajax({
                    url: '<?php echo base_url("Admin/add_admin"); ?>',
                    type: 'POST',
                    data: $(this).serialize(),
                    success: function (response) {
                        const result = JSON.parse(response);
                        if (result.status === 'success') {
                            Swal.fire('Added!', 'New admin has been added.', 'success');
                            adminTable.ajax.reload();
                            $('#addAdminForm')[0].reset();
                        } else if (result.status === 'success_with_2fa') {
                            Swal.fire({
                                title: 'Admin Added with 2FA!',
                                text: result.message,
                                icon: 'success',
                                showCancelButton: true,
                                confirmButtonText: 'Setup 2FA Now',
                                cancelButtonText: 'Setup Later'
                            }).then((swalResult) => {
                                if (swalResult.isConfirmed) {
                                    // Store admin info and show 2FA setup modal
                                    window.currentAdminId = result.admin_id;
                                    $('#setup2FAModal').modal('show');
                                }
                                adminTable.ajax.reload();
                                $('#addAdminForm')[0].reset();
                            });
                        } else {
                            Swal.fire('Error!', 'Failed to add admin.', 'error');
                        }
                    }
                });
            });

            // Handle edit button click
            $('#adminTable').on('click', '.edit-btn', function () {
                const adminId = $(this).data('id');
                const currentEmail = $(this).data('email');
                const currentUsername = $(this).data('username');

                Swal.fire({
                    title: 'Edit Admin',
                    html: `
                        <input id="editEmail" class="swal2-input" placeholder="Email" value="${currentEmail}">
                        <input id="editUsername" class="swal2-input" placeholder="Username" value="${currentUsername}">
                        <input id="editPassword" class="swal2-input" type="password" placeholder="New Password">
                    `,
                    confirmButtonText: 'Save Changes',
                    showCancelButton: true,
                    preConfirm: () => {
                        return {
                            email: $('#editEmail').val(),
                            username: $('#editUsername').val(),
                            password: $('#editPassword').val()
                        };
                    }
                }).then((result) => {
                    if (result.isConfirmed) {
                        const { email, username, password } = result.value;
                        $.ajax({
                            url: '<?php echo base_url("Admin/update_admin"); ?>/' + adminId,
                            type: 'POST',
                            data: { email, username, password },
                            success: function (response) {
                                const result = JSON.parse(response);
                                if (result.status === 'success') {
                                    Swal.fire('Updated!', 'Admin record has been updated.', 'success');
                                    adminTable.ajax.reload();
                                } else {
                                    Swal.fire('Error!', 'Failed to update admin.', 'error');
                                }
                            }
                        });
                    }
                });
            });

            // Handle delete button click
            $('#adminTable').on('click', '.delete-btn', function () {
                const adminId = $(this).data('id');

                Swal.fire({
                    title: 'Are you sure?',
                    text: "This action cannot be undone!",
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, delete it!',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?php echo base_url("Admin/delete_admin"); ?>/' + adminId,
                            type: 'DELETE',
                            success: function (response) {
                                const result = JSON.parse(response);
                                if (result.status === 'success') {
                                    Swal.fire('Deleted!', 'Admin has been deleted.', 'success');
                                    adminTable.ajax.reload();
                                } else {
                                    Swal.fire('Error!', 'Failed to delete admin.', 'error');
                                }
                            }
                        });
                    }
                });
            });

            // Handle enable 2FA button click
            $('#adminTable').on('click', '.enable-2fa-btn', function () {
                const adminId = $(this).data('id');
                const adminEmail = $(this).data('email');

                // Store admin info for later use
                window.currentAdminId = adminId;
                window.currentAdminEmail = adminEmail;

                // Show setup modal
                $('#setup2FAModal').modal('show');
            });

            // Handle disable 2FA button click
            $('#adminTable').on('click', '.disable-2fa-btn', function () {
                const adminId = $(this).data('id');
                const adminEmail = $(this).data('email');

                // Store admin info for later use
                window.currentAdminId = adminId;

                // Set admin email in modal
                $('#disable-admin-email').text(adminEmail);

                // Show disable modal
                $('#disable2FAModal').modal('show');
            });

            // Handle confirm disable 2FA
            $('#confirm-disable-2fa-btn').on('click', function () {
                const submitBtn = $(this);
                const originalText = submitBtn.html();

                submitBtn.html('<i class="fas fa-spinner fa-spin mr-2"></i>Disabling...').prop('disabled', true);

                $.ajax({
                    url: '<?php echo base_url('admin/disable_admin_2fa'); ?>/' + window.currentAdminId,
                    type: 'POST',
                    dataType: 'json',
                    success: function(response) {
                        if (response.status === 'success') {
                            showAdminAlert('disable-admin-alert', 'success', response.message);
                            setTimeout(function() {
                                $('#disable2FAModal').modal('hide');
                                adminTable.ajax.reload();
                            }, 2000);
                        } else {
                            showAdminAlert('disable-admin-alert', 'danger', response.message);
                        }
                    },
                    error: function() {
                        showAdminAlert('disable-admin-alert', 'danger', 'An error occurred. Please try again.');
                    },
                    complete: function() {
                        submitBtn.html(originalText).prop('disabled', false);
                    }
                });
            });

            // Handle enable admin 2FA form submission
            $('#enable-admin-2fa-form').on('submit', function(e) {
                e.preventDefault();

                const code = $('#admin-verification-code').val().trim();
                if (code.length !== 6 || !/^\d{6}$/.test(code)) {
                    showAdminAlert('admin-verification-alert', 'danger', 'Please enter a valid 6-digit code.');
                    return;
                }

                const submitBtn = $('#enable-admin-2fa-btn');
                const originalText = submitBtn.html();

                submitBtn.html('<i class="fas fa-spinner fa-spin mr-2"></i>Enabling...').prop('disabled', true);

                $.ajax({
                    url: '<?php echo base_url('admin/enable_admin_2fa'); ?>/' + window.currentAdminId,
                    type: 'POST',
                    data: { code: code },
                    dataType: 'json',
                    success: function(response) {
                        if (response.status === 'success') {
                            showAdminAlert('admin-verification-alert', 'success', response.message);
                            setTimeout(function() {
                                $('#setup2FAModal').modal('hide');
                                adminTable.ajax.reload();
                            }, 2000);
                        } else {
                            showAdminAlert('admin-verification-alert', 'danger', response.message);
                            $('#admin-verification-code').val('').focus();
                        }
                    },
                    error: function() {
                        showAdminAlert('admin-verification-alert', 'danger', 'An error occurred. Please try again.');
                        $('#admin-verification-code').val('').focus();
                    },
                    complete: function() {
                        submitBtn.html(originalText).prop('disabled', false);
                    }
                });
            });

            // Auto-format admin verification code input (numbers only)
            $('#admin-verification-code').on('input', function() {
                this.value = this.value.replace(/[^0-9]/g, '');
            });
        });

        // Generate QR code for admin 2FA setup
        function generateAdminQRCode() {
            $('#admin-qr-loading').show();
            $('#admin-qr-content').hide();

            $.ajax({
                url: '<?php echo base_url('admin/generate_admin_2fa_setup'); ?>/' + window.currentAdminId,
                type: 'POST',
                dataType: 'json',
                success: function(response) {
                    console.log('QR Code Response:', response); // Debug log
                    if (response.status === 'success') {
                        console.log('QR Code URL:', response.qr_code_url); // Debug log
                        $('#admin-qr-image').attr('src', response.qr_code_url);
                        $('#admin-secret-key').text(response.secret);
                        $('#admin-qr-loading').hide();
                        $('#admin-qr-content').show();
                        $('#setup-step-1').hide();
                        $('#setup-step-2').show();

                        // Add error handling for QR code image
                        $('#admin-qr-image').on('error', function() {
                            console.error('Failed to load QR code image');
                            $(this).attr('src', 'data:image/svg+xml;base64,PHN2ZyB3aWR0aD0iMjAwIiBoZWlnaHQ9IjIwMCIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIj48cmVjdCB3aWR0aD0iMTAwJSIgaGVpZ2h0PSIxMDAlIiBmaWxsPSIjZGRkIi8+PHRleHQgeD0iNTAlIiB5PSI1MCUiIGZvbnQtZmFtaWx5PSJBcmlhbCIgZm9udC1zaXplPSIxNCIgZmlsbD0iIzk5OSIgdGV4dC1hbmNob3I9Im1pZGRsZSIgZHk9Ii4zZW0iPkZhaWxlZCB0byBsb2FkIFFSIENvZGU8L3RleHQ+PC9zdmc+');
                        });
                    } else {
                        showAdminAlert('admin-verification-alert', 'danger', response.message);
                    }
                },
                error: function() {
                    showAdminAlert('admin-verification-alert', 'danger', 'An error occurred while generating QR code.');
                },
                complete: function() {
                    $('#admin-qr-loading').hide();
                }
            });
        }

        // Cancel admin 2FA setup
        function cancelAdminSetup() {
            $('#setup-step-2').hide();
            $('#setup-step-1').show();
            $('#admin-verification-code').val('');
            $('#admin-verification-alert').empty();
        }

        // Show alert in admin modals
        function showAdminAlert(containerId, type, message) {
            const alertHtml = `
                <div class="alert alert-${type} alert-dismissible fade show" role="alert">
                    ${message}
                    <button type="button" class="close" data-dismiss="alert" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
            `;
            $('#' + containerId).html(alertHtml);
        }

        // Reset modals when hidden
        $('#setup2FAModal').on('hidden.bs.modal', function () {
            cancelAdminSetup();
        });

        $('#disable2FAModal').on('hidden.bs.modal', function () {
            $('#disable-admin-alert').empty();
        });
    </script>
    
    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

</body>

</html>
