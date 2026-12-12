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
                    <h1 class="h3 mb-2 text-gray-800">Contact Support</h1>
                    <p class="mb-4">Send a message to support with your query or issue.</p>

                    <!-- Messages DataTable -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Messages List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="messagesTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Name</th>
                                            <th>Username</th>
                                            <th>Message</th>
                                            <th>Category</th>
                                            <th>Status</th>
                                            <th>Time</th>
                                            <th>Action</th>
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

    <!-- JavaScript imports -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/adminmessage.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <!-- Include Moment.js -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/moment.js/2.29.4/moment.min.js"></script>


    <script>
        $(document).ready(function () {
            // Initialize the DataTable
            moment.updateLocale('en', {
                relativeTime: {
                    future: 'in %s',
                    past: '%s',
                    s: 'a few seconds',
                    ss: '%d sec ago',
                    m: '1 min ago',
                    mm: '%d min ago',
                    h: '1 hour ago',
                    hh: '%d hours ago',
                    d: '1 day ago',
                    dd: '%d days ago',
                    M: '1 month ago',
                    MM: '%d months ago',
                    y: '1 year ago',
                    yy: '%d years ago'
                }
            });
            const messagesTable = $('#messagesTable').DataTable({
                ajax: {
                    url: '<?php echo base_url("Admin/get_new_messages"); ?>',
                    dataSrc: ''
                },
                columns: [
                    { data: 'id' },
                    { data: 'name' },
                    { data: 'username' },
                    { data: 'message' },
                    { data: 'category' },
                    {
                        data: 'status',
                        render: function (data, type, row) {
                            const statusClass = data === 'read' ? 'text-success' : 'text-danger';
                            const buttonText = data === 'read' ? 'Mark as Unread' : 'Mark as Read';
                            return `
                        <span class="${statusClass}" id="status-${row.id}">${data}</span>
                        <button class="btn btn-sm btn-secondary toggle-status-btn" data-id="${row.id}" data-status="${data}">
                            ${buttonText}
                        </button>
                    `;
                        }
                    },
                    {
                        data: 'created_at',
                        render: function (data, type, row) {
                            if (data) {
                                return moment(data).fromNow();
                            } else {
                                return 'N/A';
                            }
                        }
                    },

                    {
                        data: 'id',
                        render: function (data) {
                            return `
                        <button class="btn btn-danger btn-sm delete-btn" data-id="${data}">
                            <i class="fas fa-trash-alt"></i> Delete
                        </button>`;
                        }
                    }
                ]
            });

            // Handle toggle status button click
            $('#messagesTable').on('click', '.toggle-status-btn', function () {
                const messageId = $(this).data('id');
                const currentStatus = $(this).data('status');
                const newStatus = currentStatus === 'read' ? 'unread' : 'read';

                // If setting to "read," prompt for a reply
                if (newStatus === 'read') {
                    Swal.fire({
                        title: 'Reply to Message',
                        input: 'textarea',
                        inputLabel: 'Your reply:',
                        inputPlaceholder: 'Type your reply here...',
                        showCancelButton: true,
                        confirmButtonText: 'Save Reply & Mark as Read',
                        preConfirm: (reply) => {
                            return new Promise((resolve) => {
                                $.ajax({
                                    url: '<?php echo base_url("Admin/toggle_message_status"); ?>/' + messageId,
                                    type: 'POST',
                                    data: { status: newStatus, reply: reply },
                                    success: function (response) {
                                        const result = JSON.parse(response);
                                        if (result.status === 'success') {
                                            Swal.fire('Updated!', 'The message status and reply have been saved.', 'success');
                                            messagesTable.ajax.reload(); // Reload the DataTable
                                        } else {
                                            Swal.fire('Error!', 'Failed to update the message.', 'error');
                                        }
                                    },
                                    error: function () {
                                        Swal.fire('Error!', 'Server error. Try again later.', 'error');
                                    }
                                });
                            });
                        }
                    });
                } else {
                    // For toggling to unread, no reply is needed
                    $.ajax({
                        url: '<?php echo base_url("Admin/toggle_message_status"); ?>/' + messageId,
                        type: 'POST',
                        data: { status: newStatus },
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Updated!', 'The message status has been updated.', 'success');
                                messagesTable.ajax.reload(); // Reload the DataTable
                            } else {
                                Swal.fire('Error!', 'Failed to update the message status.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error!', 'Server error. Try again later.', 'error');
                        }
                    });
                }
            });
        });


        // Handle delete button click
        $('#messagesTable').on('click', '.delete-btn', function () {
            const messageId = $(this).data('id');

            Swal.fire({
                title: 'Are you sure?',
                text: "This action cannot be undone!",
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#3085d6',
                cancelButtonColor: '#d33',
                confirmButtonText: 'Yes, delete it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?php echo base_url("Admin/delete_message"); ?>/' + messageId,
                        type: 'DELETE',
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Deleted!', 'The message has been deleted.', 'success');
                                messagesTable.ajax.reload(); // Reload the DataTable
                            } else {
                                Swal.fire('Error!', 'Failed to delete the message.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error!', 'Server error. Try again later.', 'error');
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