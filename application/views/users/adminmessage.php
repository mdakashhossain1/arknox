<h1 class="h3 mb-2 text-gray-800">My Messages</h1>
<p class="mb-4">These are messages related to your account.</p>

<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Message List</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="userMessagesTable" class="table table-bordered" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Message</th>
                        <th>Date</th>
                    </tr>
                </thead>
                <tbody>
                </tbody>
            </table>
        </div>
    </div>
</div>

<?php
start_js();
?>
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

    $('#userMessagesTable').DataTable({
        ajax: {
            url: base_url + 'Users/get_user_messages_send_by_admin',
            dataSrc: ''
        },
        columns: [
            { data: 'id' },
            { data: 'message' },
            {
                data: 'created_at',
                render: function (data, type, row) {
                    if (data) {
                        return moment(data).fromNow();
                    } else {
                        return 'N/A';
                    }
                }
            }
        ]
    });
});
</script>
<?php
end_js();
?>
