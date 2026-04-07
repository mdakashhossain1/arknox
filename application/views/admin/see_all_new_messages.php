<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

                    <h1 class="h3 mb-2 text-gray-800">Contact Support</h1>
                    <p class="mb-4">Send a message to support with your query or issue.</p>

                    <!-- Messages DataTable -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Messages List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="messagesTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%" cellspacing="0">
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
                            </div><!-- /.table-responsive -->
                        </div><!-- /.card-body -->
                    </div><!-- /.card -->

<?php start_js(); ?>
    <script src="<?php echo base_url(); ?>assets/admin/js/adminmessage.js"></script>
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
<?php end_js(); ?>
