<!-- JavaScript for Notifications -->
<script>
    $(document).ready(function () {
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
                            // Map icon_bg to Tailwind color
                            const bgMap = {
                                'bg-success': 'bg-green-500',
                                'bg-primary': 'bg-blue-500',
                                'bg-warning': 'bg-yellow-500',
                                'bg-danger': 'bg-red-500',
                                'bg-info': 'bg-cyan-500'
                            };
                            const twBg = bgMap[notification.icon_bg] || 'bg-orange-500';

                            const notificationItem = `
                                <a class="flex items-center gap-3 px-4 py-3 hover:bg-base-200 text-sm text-base-content border-b border-base-200 last:border-0 !no-underline"
                                   href="${notification.link}">
                                    <div class="w-9 h-9 rounded-full flex items-center justify-center shrink-0 ${twBg}">
                                        <i class="${notification.icon} text-white text-xs"></i>
                                    </div>
                                    <div class="min-w-0 flex-1">
                                        <div class="font-semibold truncate">${notification.title}</div>
                                        <div class="text-base-content/60 truncate text-xs">${notification.message}</div>
                                        <div class="text-base-content/40 text-xs mt-0.5">${timeAgo}</div>
                                    </div>
                                </a>
                            `;
                            alertsContainer.append(notificationItem);
                        });
                    } else {
                        alertsCount.text(0);
                        alertsCount.hide();
                        alertsContainer.html(`
                            <div class="py-6 text-center text-base-content/50 text-sm">
                                <i class="fas fa-bell-slash mb-2 text-lg"></i>
                                <p>No new notifications</p>
                            </div>
                        `);
                    }
                },
                error: function () {
                    console.error('Unable to fetch notifications.');
                    $('#alertsCount').text(0).hide();
                    $('#alertsContainer').html(`
                        <div class="py-6 text-center text-error text-sm">
                            <i class="fas fa-exclamation-circle mb-2 text-lg"></i>
                            <p>Error loading notifications</p>
                        </div>
                    `);
                }
            });
        }

        fetchNotifications();
        setInterval(fetchNotifications, 30000);
    });
</script>

<script>
    $(document).ready(function () {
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
                                <a class="flex items-center gap-3 px-4 py-3 hover:bg-base-200 text-sm text-base-content border-b border-base-200 last:border-0 !no-underline"
                                   href="<?php echo base_url('admin/see_all_messages'); ?>">
                                    <div class="relative shrink-0">
                                        <img class="w-9 h-9 rounded-full object-cover border border-base-300"
                                             src="<?php echo base_url('uploads/profile_pictures/profile.png'); ?>"
                                             onerror="this.src='https://ui-avatars.com/api/?name=${encodeURIComponent(message.username)}&background=F25C05&color=fff&size=40'"
                                             alt="${message.username}">
                                        <span class="absolute bottom-0 right-0 w-2.5 h-2.5 bg-green-500 rounded-full border-2 border-base-100"></span>
                                    </div>
                                    <div class="min-w-0 flex-1">
                                        <div class="font-semibold text-xs truncate">${message.username}</div>
                                        <div class="text-base-content/70 truncate text-xs">${message.message}</div>
                                        <div class="text-base-content/40 text-xs mt-0.5">${timeAgo}</div>
                                    </div>
                                </a>
                            `;
                            messagesContainer.append(messageItem);
                        });
                    } else {
                        unreadCount.text(0);
                        unreadCount.hide();
                        messagesContainer.html(`
                            <div class="py-6 text-center text-base-content/50 text-sm">
                                <i class="fas fa-envelope-open mb-2 text-lg"></i>
                                <p>No new messages</p>
                            </div>
                        `);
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
    $(document).ready(function () {
        var serverTime = new Date('<?php echo date("Y-m-d H:i:s"); ?>');

        function updateClock() {
            serverTime.setSeconds(serverTime.getSeconds() + 1);

            var hours = serverTime.getHours();
            var minutes = serverTime.getMinutes();
            var seconds = serverTime.getSeconds();
            var ampm = hours >= 12 ? 'PM' : 'AM';

            hours = hours % 12;
            hours = hours ? hours : 12;
            minutes = minutes < 10 ? '0' + minutes : minutes;
            seconds = seconds < 10 ? '0' + seconds : seconds;

            $('#serverClock').text(hours + ':' + minutes + ':' + seconds + ' ' + ampm);
        }

        setInterval(updateClock, 1000);
        updateClock();
    });
</script>
