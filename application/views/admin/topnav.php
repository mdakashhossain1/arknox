<!-- ============================
     TOP NAV  (Arknox Admin)
     ============================ -->
<header class="sticky top-0 z-[999]">

    <!-- Orange accent line -->
    <div class="h-[3px] bg-gradient-to-r from-orange-500 via-orange-400 to-orange-600"></div>

    <div class="navbar bg-base-100/95 backdrop-blur-sm border-b border-base-200 shadow-sm px-3 min-h-[60px]">

        <!-- ── Left ── -->
        <div class="navbar-start gap-2">

            <!-- Mobile drawer toggle -->
            <label for="admin-drawer" class="btn btn-ghost btn-circle lg:hidden">
                <i class="fas fa-bars text-lg text-base-content"></i>
            </label>

            <!-- Brand name (mobile only) -->
            <a href="<?php echo base_url('admin/dashboard'); ?>"
               class="lg:hidden font-extrabold text-base tracking-widest uppercase text-orange-600 !no-underline">
                Arknox
            </a>

            <!-- Desktop: page breadcrumb hint -->
            <div class="hidden lg:flex items-center gap-2 text-sm text-base-content/50 font-medium ml-1">
                <i class="fas fa-house text-orange-500 text-xs"></i>
                <span class="text-orange-500">/</span>
                <span class="text-base-content/70">Admin Panel</span>
            </div>
        </div>

        <!-- ── Right ── -->
        <div class="navbar-end gap-0.5">

            <!-- Live Clock (desktop) -->
            <div class="hidden md:flex flex-col items-end leading-tight mr-2">
                <span id="serverClock"
                      class="font-mono font-bold text-sm text-orange-600 tabular-nums">
                    <?php echo date('h:i:s A'); ?>
                </span>
                <span class="text-[10px] text-base-content/40 font-medium">
                    <?php echo date('D, d M Y'); ?>
                </span>
            </div>

            <!-- Divider (desktop) -->
            <div class="hidden md:block w-px h-6 bg-base-200 mx-1"></div>

            <!-- Notifications Dropdown -->
            <div class="dropdown dropdown-end">
                <div class="indicator relative">
                    <span class="indicator-item badge badge-error badge-sm z-10 min-w-[18px] h-[18px]
                                 text-[10px] font-bold leading-none flex items-center justify-center px-1"
                          id="alertsCount" style="display:none;">0</span>
                    <div tabindex="0" role="button"
                         class="btn btn-ghost btn-circle btn-sm">
                        <i class="fas fa-bell text-base text-base-content"></i>
                    </div>
                </div>
                <div tabindex="0"
                     class="dropdown-content z-[1050] bg-base-100 rounded-2xl shadow-2xl w-80 mt-3 border border-base-200 overflow-hidden">
                    <!-- Header -->
                    <div class="flex items-center justify-between px-4 py-3
                                bg-gradient-to-r from-orange-500 to-orange-600">
                        <div class="flex items-center gap-2 text-white">
                            <i class="fas fa-bell text-sm"></i>
                            <span class="font-bold text-sm">Notifications</span>
                        </div>
                        <span id="alertsCountBadge"
                              class="badge badge-sm bg-white/20 text-white border-white/30 text-xs"></span>
                    </div>
                    <!-- Body -->
                    <div id="alertsContainer" class="max-h-72 overflow-y-auto divide-y divide-base-200">
                        <div class="flex items-center justify-center py-8 text-base-content/40 text-sm gap-2">
                            <i class="fas fa-spinner fa-spin text-orange-400"></i> Loading…
                        </div>
                    </div>
                    <!-- Footer -->
                    <a href="<?php echo base_url('admin/users'); ?>"
                       class="flex items-center justify-center gap-1.5 py-2.5 text-xs font-semibold
                              text-orange-600 hover:bg-orange-50 border-t border-base-200 !no-underline
                              transition-colors duration-150">
                        View all users <i class="fas fa-arrow-right text-[10px]"></i>
                    </a>
                </div>
            </div>

            <!-- Messages Dropdown -->
            <div class="dropdown dropdown-end">
                <div class="indicator relative">
                    <span class="indicator-item badge badge-error badge-sm z-10 min-w-[18px] h-[18px]
                                 text-[10px] font-bold leading-none flex items-center justify-center px-1"
                          id="unreadCount" style="display:none;">0</span>
                    <div tabindex="0" role="button"
                         class="btn btn-ghost btn-circle btn-sm">
                        <i class="fas fa-envelope text-base text-base-content"></i>
                    </div>
                </div>
                <div tabindex="0"
                     class="dropdown-content z-[1050] bg-base-100 rounded-2xl shadow-2xl w-80 mt-3 border border-base-200 overflow-hidden">
                    <!-- Header -->
                    <div class="flex items-center justify-between px-4 py-3
                                bg-gradient-to-r from-blue-500 to-blue-600">
                        <div class="flex items-center gap-2 text-white">
                            <i class="fas fa-envelope text-sm"></i>
                            <span class="font-bold text-sm">Messages</span>
                        </div>
                        <span id="messagesCountBadge"
                              class="badge badge-sm bg-white/20 text-white border-white/30 text-xs"></span>
                    </div>
                    <!-- Body -->
                    <div id="messagesContainer" class="max-h-72 overflow-y-auto divide-y divide-base-200">
                        <div class="flex items-center justify-center py-8 gap-2">
                            <span class="loading loading-spinner loading-sm text-blue-500"></span>
                            <span class="text-sm text-base-content/40">Loading…</span>
                        </div>
                    </div>
                    <!-- Footer -->
                    <a href="<?php echo base_url('admin/see_all_messages'); ?>"
                       class="flex items-center justify-center gap-1.5 py-2.5 text-xs font-semibold
                              text-blue-600 hover:bg-blue-50 border-t border-base-200 !no-underline
                              transition-colors duration-150">
                        View all messages <i class="fas fa-arrow-right text-[10px]"></i>
                    </a>
                </div>
            </div>

            <!-- Divider -->
            <div class="hidden sm:block w-px h-6 bg-base-200 mx-1"></div>

            <!-- User Dropdown -->
            <div class="dropdown dropdown-end">
                <div tabindex="0" role="button"
                     class="btn btn-ghost flex items-center gap-2 px-2 py-1 rounded-xl h-auto min-h-0">
                    <div class="relative">
                        <img src="<?php echo base_url('uploads/profile_pictures/profile.png'); ?>"
                             alt="Admin"
                             class="w-8 h-8 rounded-full border-2 border-orange-500 object-cover"
                             onerror="this.src='https://ui-avatars.com/api/?name=Admin&background=F25C05&color=fff&size=60'">
                        <span class="absolute -bottom-0.5 -right-0.5 w-2.5 h-2.5 bg-green-400 rounded-full border-2 border-base-100"></span>
                    </div>
                    <div class="hidden lg:flex flex-col items-start leading-tight">
                        <span class="font-bold text-sm text-base-content">
                            <?php echo $this->session->userdata('username') ?: 'Admin'; ?>
                        </span>
                        <span class="text-[10px] text-orange-500 font-medium">Administrator</span>
                    </div>
                    <i class="fas fa-chevron-down text-[10px] text-base-content opacity-40 hidden lg:block"></i>
                </div>

                <div tabindex="0"
                     class="dropdown-content z-[1050] bg-base-100 rounded-2xl shadow-2xl w-60 mt-3 border border-base-200 overflow-hidden">

                    <!-- Profile card header -->
                    <div class="relative bg-gradient-to-br from-orange-500 via-orange-600 to-orange-700 px-4 pt-5 pb-8">
                        <div class="flex items-center gap-3">
                            <div class="relative shrink-0">
                                <img src="<?php echo base_url('uploads/profile_pictures/profile.png'); ?>"
                                     alt="Admin"
                                     class="w-12 h-12 rounded-2xl border-2 border-white/50 object-cover shadow-lg"
                                     onerror="this.src='https://ui-avatars.com/api/?name=Admin&background=F25C05&color=fff&size=80'">
                                <span class="absolute -bottom-0.5 -right-0.5 w-3 h-3 bg-green-400 rounded-full border-2 border-orange-600"></span>
                            </div>
                            <div class="min-w-0">
                                <div class="font-bold text-white text-sm truncate leading-tight">
                                    <?php echo $this->session->userdata('username') ?: 'Admin'; ?>
                                </div>
                                <div class="text-orange-200 text-xs mt-0.5">Administrator</div>
                                <span class="inline-flex items-center gap-1 mt-1 text-[10px] bg-white/20 text-white rounded-full px-2 py-0.5">
                                    <span class="w-1.5 h-1.5 bg-green-300 rounded-full"></span> Online
                                </span>
                            </div>
                        </div>
                    </div>

                    <!-- Wave divider effect -->
                    <div class="bg-gradient-to-br from-orange-500 via-orange-600 to-orange-700 h-3">
                        <div class="h-3 bg-base-100 rounded-t-2xl"></div>
                    </div>

                    <!-- Menu items -->
                    <ul class="menu menu-sm px-2 pb-2 gap-0.5">
                        <li>
                            <a href="<?php echo base_url('admin/add_admin_view'); ?>"
                               class="flex items-center gap-3 rounded-xl py-2.5 text-sm font-medium text-base-content">
                                <span class="w-7 h-7 rounded-lg bg-orange-500/10 flex items-center justify-center shrink-0">
                                    <i class="fas fa-user-plus text-orange-500 text-xs"></i>
                                </span>
                                Add Admin
                            </a>
                        </li>
                        <li>
                            <a href="<?php echo base_url('admin/general_setting_admin'); ?>"
                               class="flex items-center gap-3 rounded-xl py-2.5 text-sm font-medium text-base-content">
                                <span class="w-7 h-7 rounded-lg bg-blue-500/10 flex items-center justify-center shrink-0">
                                    <i class="fas fa-cogs text-blue-500 text-xs"></i>
                                </span>
                                Settings
                            </a>
                        </li>
                        <li>
                            <a href="<?php echo base_url('admin/dashboard'); ?>"
                               class="flex items-center gap-3 rounded-xl py-2.5 text-sm font-medium text-base-content">
                                <span class="w-7 h-7 rounded-lg bg-purple-500/10 flex items-center justify-center shrink-0">
                                    <i class="fas fa-gauge-high text-purple-500 text-xs"></i>
                                </span>
                                Dashboard
                            </a>
                        </li>
                        <div class="divider my-1 h-0"></div>
                        <li>
                            <a href="<?php echo base_url('login/logout'); ?>"
                               class="flex items-center gap-3 rounded-xl py-2.5 text-sm font-medium text-error hover:bg-red-500/10">
                                <span class="w-7 h-7 rounded-lg bg-red-500/10 flex items-center justify-center shrink-0">
                                    <i class="fas fa-right-from-bracket text-red-500 text-xs"></i>
                                </span>
                                Logout
                            </a>
                        </li>
                    </ul>
                </div>
            </div>

        </div>
    </div>
</header>
