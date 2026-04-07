<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>

                    <h1 class="h3 mb-4 text-gray-800">Submit a New Message</h1>

                    <!-- Message Submission Form -->
                    <div class="card shadow mb-4">
                        <div class="card-body">
                            <form id="messageForm">
                                <!-- Hidden fields for user details -->
                                <input type="hidden" id="user_id" name="user_id"
                                    value="<?php echo htmlspecialchars($id); ?>">
                                <input type="hidden" id="username" name="username"
                                    value="<?php echo htmlspecialchars($username); ?>">
                                <input type="hidden" id="email" name="email"
                                    value="<?php echo htmlspecialchars($email); ?>">
                                <input type="hidden" id="name" name="name"
                                    value="<?php echo htmlspecialchars($name); ?>">

                                <div class="form-group">
                                    <label for="message">Message:</label>
                                    <textarea class="form-control" id="message" name="message" rows="4"
                                        required></textarea>
                                </div>
                                <button type="submit" class="btn btn-primary">Submit</button>
                            </form>
                        </div>
                    </div>

                <!-- Messages DataTable -->
                    <h1 class="h3 mb-4 text-gray-800">See All Messages</h1>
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

                <!-- Edit Message Modal -->
                <div class="modal fade" id="editMessageModal" tabindex="-1" role="dialog"
                    aria-labelledby="editMessageModalLabel" aria-hidden="true">
                    <div class="modal-dialog" role="document">
                        <div class="modal-content">
                            <div class="modal-header">
                                <h5 class="modal-title" id="editMessageModalLabel">Edit Message</h5>
                                <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                                    <span aria-hidden="true">&times;</span>
                                </button>
                            </div>
                            <form id="editMessageForm">
                                <div class="modal-body">
                                    <input type="hidden" id="editMessageId" name="id">
                                    <div class="form-group">
                                        <label for="editMessageContent">Message</label>
                                        <textarea class="form-control" id="editMessageContent" name="message" rows="4"
                                            required></textarea>
                                    </div>
                                </div>
                                <div class="modal-footer">
                                    <button type="button" class="btn btn-secondary" data-dismiss="modal">Cancel</button>
                                    <button type="submit" class="btn btn-primary">Save Changes</button>
                                </div>
                            </form>
                        </div><!-- /.modal-content -->
                    </div><!-- /.modal-dialog -->
                </div><!-- /.modal -->

<?php start_js(); ?>
    <script>
        $(document).ready(function () {
            // Initialize DataTable with AJAX data source
            const messagesTable = $('#messagesTable').DataTable({
                ajax: {
                    url: '<?php echo base_url("Admin/get_messages_send_by_admin"); ?>',
                    dataSrc: ''
                },
                columns: [
                    { data: 'id' },
                    { data: 'name' },
                    { data: 'username' },
                    { data: 'message' },
                    {
                        data: 'created_at',
                        render: function (data) {
                            return data ? moment(data).fromNow() : 'N/A';
                        }
                    },
                    {
                        data: 'id',
                        render: function (data) {
                            return `
                                <button class="btn btn-danger btn-sm delete-btn" data-id="${data}">
                                    <i class="fas fa-trash-alt"></i> Delete
                                </button>
                                <button class="btn btn-success btn-sm edit-btn" data-id="${data}"><i class="fas fa-edit"></i> Edit</button>`;

                        }
                    }
                ]
            });

            // Handle form submission to add a new message
            $('#messageForm').on('submit', function (event) {
                event.preventDefault();
                const message = $('#message').val().trim();

                if (message === '') {
                    Swal.fire({
                        title: 'Error!',
                        text: 'Message cannot be empty.',
                        icon: 'error',
                        confirmButtonText: 'OK'
                    });
                    return;
                }

                // Send AJAX request to save the message
                $.ajax({
                    url: '<?php echo base_url("Admin/save_message"); ?>',
                    type: 'POST',
                    data: {
                        message: message,
                        user_id: $('#user_id').val(),
                        username: $('#username').val(),
                        email: $('#email').val(),
                        name: $('#name').val(),
                    },
                    success: function (response) {
                        const result = JSON.parse(response);
                        if (result.status === 'success') {
                            Swal.fire({
                                title: 'Saved!',
                                text: result.message,
                                icon: 'success',
                                confirmButtonText: 'OK'
                            }).then(() => {
                                $('#message').val(''); // Clear the form
                                messagesTable.ajax.reload(null, false); // Reload DataTable without resetting pagination
                            });
                        } else {
                            Swal.fire({
                                title: 'Error!',
                                text: result.message,
                                icon: 'error',
                                confirmButtonText: 'OK'
                            });
                        }
                    },
                    error: function () {
                        Swal.fire({
                            title: 'Error!',
                            text: 'Unable to save the message due to a server issue.',
                            icon: 'error',
                            confirmButtonText: 'OK'
                        });
                    }
                });
            });

            // Handle delete button click with SweetAlert loader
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
                        // Show SweetAlert loader
                        Swal.fire({
                            title: 'Deleting...',
                            text: 'Please wait while we delete the message.',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading();
                            }
                        });

                        // Send AJAX request to delete the message
                        $.ajax({
                            url: '<?php echo base_url("Admin/delete_message_send_by_admin"); ?>',
                            type: 'POST',
                            data: { id: messageId },
                            success: function (response) {
                                Swal.close(); // Close the loader
                                if (response.status) {
                                    Swal.fire('Deleted!', response.message, 'success');
                                    messagesTable.ajax.reload(null, false); // Reload DataTable without resetting pagination
                                } else {
                                    Swal.fire('Error!', response.message, 'error');
                                }
                            },
                            error: function () {
                                Swal.close();
                                Swal.fire('Error!', 'Server error. Try again later.', 'error');
                            }
                        });
                    }
                });
            });
            // Handle "Edit" button click to populate the modal with current message data
            $('#messagesTable').on('click', '.edit-btn', function () {
                const messageId = $(this).data('id');

                // Fetch message details from DataTable row data
                const rowData = messagesTable.row($(this).parents('tr')).data();

                // Set data in the modal
                $('#editMessageId').val(rowData.id);
                $('#editMessageContent').val(rowData.message);

                // Show the modal
                $('#editMessageModal').modal('show');
            });

            // Handle form submission for editing a message
            $('#editMessageForm').on('submit', function (event) {
                event.preventDefault();

                // Send AJAX request to update message
                $.ajax({
                    url: '<?php echo base_url("Admin/update_message_send_by_admin"); ?>',
                    type: 'POST',
                    data: {
                        id: $('#editMessageId').val(),
                        message: $('#editMessageContent').val()
                    },
                    success: function (response) {
                        if (response.status) {
                            Swal.fire('Updated!', response.message, 'success');
                            $('#editMessageModal').modal('hide');
                            messagesTable.ajax.reload(null, false);
                        } else {
                            Swal.fire('Error!', response.message, 'error');
                        }
                    },
                    error: function () {
                        Swal.fire('Error!', 'Server error. Try again later.', 'error');
                    }
                });
            });
        });


    </script>
<?php end_js(); ?>
