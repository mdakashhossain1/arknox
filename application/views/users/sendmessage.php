<!-- CONTENT ONLY - No HTML/head/body tags needed -->
<!-- Master layout handles all structure, sidebar, topnav, footer -->

<h1 class="h3 mb-2 text-gray-800">Contact Us</h1>
<p class="mb-4">Send a message to support with your query or issue.</p>

<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Send a Message</h6>
    </div>
    <div class="card-body">
        <form id="contactForm">
            <input type="hidden" name="username"
                value="<?php echo $this->session->userdata('username'); ?>">
            <input type="hidden" name="email"
                value="<?php echo $this->session->userdata('email'); ?>">

            <div class="mb-3">
                <label for="name" class="form-label">Name</label>
                <input type="text" class="form-control" id="name" name="name"
                    value="<?php echo $this->session->userdata('first_name'); ?>" readonly>
            </div>

            <div class="mb-3">
                <label for="message" class="form-label">Message</label>
                <textarea class="form-control" id="message" name="message" rows="4"
                    required></textarea>
            </div>

            <div class="mb-3">
                <label for="category" class="form-label">Category</label>
                <select class="form-control" id="category" name="category" required>
                    <option value="support">Support</option>
                    <option value="project">Need a Project</option>
                    <option value="update">Need Update</option>
                    <option value="status">Project Status</option>
                    <option value="payment">Payment Issue</option>
                    <option value="others">Others</option>
                </select>
            </div>

            <div class="mb-3" id="otherCategory" style="display: none;">
                <label for="otherText" class="form-label">Other Category</label>
                <input type="text" class="form-control" id="otherText" name="otherText">
            </div>

            <button type="submit" class="btn btn-success btn-icon-split">
                <span class="icon text-white-50">
                    <i class="fas fa-paper-plane"></i>
                </span>
                <span class="text">Send Message</span>
            </button>
        </form>
    </div>
</div>

<!-- Messages DataTable -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Messages List</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="messagesTable" class="table table-bordered table-hover" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Name</th>
                        <th>Message</th>
                        <th>Category</th>
                        <th>Status</th>
                        <th>Date</th>
                        <th>Reply</th>
                        <th>Action</th>
                    </tr>
                </thead>
                <tbody>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php
//===============================================
// PAGE-SPECIFIC JAVASCRIPT
//===============================================
start_js();
?>
<script>
$(document).ready(function () {
    // Initialize DataTable
    const messagesTable = $('#messagesTable').DataTable({
        ajax: {
            url: base_url + 'Users/get_messages',
            dataSrc: ''
        },
        columns: [
            { data: 'id' },
            { data: 'name' },
            { data: 'message' },
            { data: 'category' },
            {
                data: 'status',
                render: function (data) {
                    const statusClass = data === 'read' ? 'text-success' : 'text-danger';
                    return `<span class="${statusClass}">${data}</span>`;
                }
            },
            {
                data: 'created_at',
                render: function (data) {
                    if (data) {
                        const time = new Date(data).getTime() / 1000;
                        const now = new Date().getTime() / 1000;
                        const diff = now - time;

                        if (diff < 60) {
                            return 'Just now';
                        } else if (diff < 3600) {
                            return Math.floor(diff / 60) + ' min ago';
                        } else if (diff < 86400) {
                            return Math.floor(diff / 3600) + ' hours ago';
                        } else {
                            return Math.floor(diff / 86400) + ' days ago';
                        }
                    }
                    return 'N/A';
                }
            },
            {
                data: 'reply',
                render: function (data) {
                    return data ? data : '';
                },
                visible: false
            },
            {
                data: 'id',
                render: function (data) {
                    return `
                        <button class="btn btn-danger btn-sm delete-record"
                                data-id="${data}"
                                data-table="messages"
                                data-reload="datatable">
                            <i class="fas fa-trash-alt"></i> Delete
                        </button>`;
                }
            }
        ],
        initComplete: function (settings, json) {
            let hasReply = json.some(row => row.reply);
            messagesTable.column(6).visible(hasReply);
        },
        pageLength: 10,
        order: [[0, 'desc']]
    });

    // Show/hide "Other" category input
    $('#category').change(function () {
        if ($(this).val() === 'others') {
            $('#otherCategory').show();
        } else {
            $('#otherCategory').hide();
        }
    });

    // Handle form submission
    $('#contactForm').on('submit', function (event) {
        event.preventDefault();
        const formData = $(this).serialize();

        $.ajax({
            url: base_url + 'Users/send_message',
            type: 'POST',
            data: formData,
            success: function (response) {
                const result = JSON.parse(response);
                if (result.status === 'success') {
                    showSuccess('Message Sent!', 'Your message has been sent successfully.');
                    $('#contactForm')[0].reset();
                    $('#otherCategory').hide();
                    messagesTable.ajax.reload();
                } else {
                    showError('Error!', 'An error occurred. Please try again.');
                }
            },
            error: function () {
                showError('Error!', 'Unable to send the message due to a server issue.');
            }
        });
    });
});
</script>
<?php
end_js();
?>
