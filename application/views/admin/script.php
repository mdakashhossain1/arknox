<!-- JavaScript for Notifications -->
<script>
                $(document).ready(function () {
                                // Function to fetch notifications
                                function fetchNotifications() {
                                                $.ajax({
                                                                url: '<?php echo base_url("Admin/get_notifications"); ?>',
                                                                type: 'GET',
                                                                dataType: 'json',
                                                                success: function (notifications) {
                                                                                const alertsContainer = $('#alertsContainer');
                                                                                const alertsCount = $('#alertsCount');
                                                                                alertsContainer.empty();

                                                                                if (notifications.length > 0) {
                                                                                                alertsCount.text(notifications.length);
                                                                                                alertsCount.show();

                                                                                                notifications.forEach(function (notification) {
                                                                                                                const timeAgo = moment(notification.time).fromNow();

                                                                                                                const notificationItem = `
                            <a class="dropdown-item d-flex align-items-center" href="${notification.link}">
                                <div class="mr-3">
                                    <div class="icon-circle ${notification.icon_bg}">
                                        <i class="${notification.icon} text-white"></i>
                                    </div>
                                </div>
                                <div>
                                    <div class="small text-gray-500">${timeAgo}</div>
                                    <span class="font-weight-bold">${notification.title}</span>
                                    <div class="text-truncate">${notification.message}</div>
                                </div>
                            </a>
                        `;
                                                                                                                alertsContainer.append(notificationItem);
                                                                                                });
                                                                                } else {
                                                                                                alertsCount.text(0);
                                                                                                alertsCount.hide();
                                                                                                const noNotifications = `
                        <a class="dropdown-item d-flex align-items-center" href="#">
                            <div class="font-weight-bold text-center w-100">
                                <div class="text-truncate">No new notifications</div>
                            </div>
                        </a>
                    `;
                                                                                                alertsContainer.append(noNotifications);
                                                                                }
                                                                },
                                                                error: function () {
                                                                                console.error('Unable to fetch notifications.');
                                                                                const alertsContainer = $('#alertsContainer');
                                                                                const alertsCount = $('#alertsCount');
                                                                                alertsCount.text(0);
                                                                                alertsCount.hide();
                                                                                alertsContainer.html(`
                    <a class="dropdown-item d-flex align-items-center" href="#">
                        <div class="font-weight-bold text-center w-100">
                            <div class="text-truncate">Error loading notifications</div>
                        </div>
                    </a>
                `);
                                                                }
                                                });
                                }

                                // Fetch notifications on page load
                                fetchNotifications();

                                // Refresh notifications every 30 seconds
                                setInterval(fetchNotifications, 30000);
                });
</script>

<script>
                $(document).ready(function () {
                                // Function to fetch unread messages
                                function fetchUnreadMessages() {
                                                $.ajax({
                                                                url: '<?php echo base_url("Admin/get_unread_messages"); ?>',
                                                                type: 'GET',
                                                                dataType: 'json',
                                                                success: function (messages) {
                                                                                const messagesContainer = $('#messagesContainer');
                                                                                const unreadCount = $('#unreadCount');
                                                                                messagesContainer.empty();

                                                                                if (messages.length > 0) {
                                                                                                unreadCount.text(messages.length);
                                                                                                unreadCount.show();

                                                                                                messages.forEach(function (message) {
                                                                                                                const timeAgo = moment(message.created_at).fromNow();

                                                                                                                const messageItem = `
                                <a class="dropdown-item d-flex align-items-center" href="<?php echo base_url('Admin/see_all_messages/'); ?>">
                                    <div class="dropdown-list-image mr-3">
                                        <img class="rounded-circle" src="<?php echo base_url('./uploads/profile_pictures/profile.png') ?>" alt="...">
                                        <div class="status-indicator bg-success"></div>
                                    </div>
                                    <div class="font-weight-bold">
                                        <div class="text-truncate">${message.message}</div>
                                        <div class="small text-gray-500">${message.username} · ${timeAgo}</div>
                                    </div>
                                </a>
                            `;
                                                                                                                messagesContainer.append(messageItem);
                                                                                                });
                                                                                } else {
                                                                                                unreadCount.text(0);
                                                                                                unreadCount.hide();
                                                                                                const noMessages = `
                            <a class="dropdown-item d-flex align-items-center" href="#">
                                <div class="font-weight-bold text-center w-100">
                                    <div class="text-truncate">No new messages</div>
                                </div>
                            </a>
                        `;
                                                                                                messagesContainer.append(noMessages);
                                                                                }
                                                                },
                                                                error: function () {
                                                                                console.error('Unable to fetch unread messages.');
                                                                }
                                                });
                                }
                                fetchUnreadMessages();
                                setInterval(fetchUnreadMessages, 60000);
                });
</script>

<!-- Real-time Clock Script -->
<script>
    $(document).ready(function() {
        // Get initial server time from PHP
        var serverTime = new Date('<?php echo date("Y-m-d H:i:s"); ?>');

        function updateClock() {
            // Increment server time by 1 second
            serverTime.setSeconds(serverTime.getSeconds() + 1);

            // Format time in 12-hour format
            var hours = serverTime.getHours();
            var minutes = serverTime.getMinutes();
            var seconds = serverTime.getSeconds();
            var ampm = hours >= 12 ? 'PM' : 'AM';

            // Convert to 12-hour format
            hours = hours % 12;
            hours = hours ? hours : 12; // 0 should be 12

            // Add leading zeros
            minutes = minutes < 10 ? '0' + minutes : minutes;
            seconds = seconds < 10 ? '0' + seconds : seconds;

            // Update the clock display
            var timeString = hours + ':' + minutes + ':' + seconds + ' ' + ampm;
            $('#serverClock').text(timeString);
        }

        // Update clock every second
        setInterval(updateClock, 1000);

        // Initial update
        updateClock();
    });
</script>