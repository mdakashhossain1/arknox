<?php
defined('BASEPATH') or exit('No direct script access allowed');

// Pre-compute stats
$total_users = !empty($users) ? count($users) : 0;
$kyc_done = 0; $kyc_pending = 0; $google_users = 0;
if (!empty($users)) {
    foreach ($users as $_u) {
        if (!empty($_u->gender) && !empty($_u->dob) && !empty($_u->citizenship) && !empty($_u->kyc_document)) $kyc_done++;
        else $kyc_pending++;
        if (!empty($_u->google_id) || !empty($_u->oauth_uid)) $google_users++;
    }
}
?>

<!--
  Alpine is used only for modal open/close state — no methods, no API calls.
  htmx handles all HTTP: loading the edit form, saving, deleting.
  hx-confirm on delete buttons triggers the global SweetAlert2 handler in master_layout.
-->
<div>

    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Users</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Manage all registered users and their data</p>
        </div>
    </div>

    <!-- Stats Cards -->
    <div class="grid grid-cols-2 lg:grid-cols-4 gap-4 mb-6">
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-4 flex items-center gap-4">
            <div class="w-11 h-11 rounded-xl bg-orange-100 flex items-center justify-center shrink-0">
                <i class="fas fa-users text-orange-600"></i>
            </div>
            <div>
                <p class="text-base-content/60 text-xs font-medium uppercase tracking-wide m-0">Total Users</p>
                <p class="text-2xl font-bold text-base-content m-0"><?php echo $total_users; ?></p>
            </div>
        </div>
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-4 flex items-center gap-4">
            <div class="w-11 h-11 rounded-xl bg-green-100 flex items-center justify-center shrink-0">
                <i class="fas fa-id-card-clip text-green-600"></i>
            </div>
            <div>
                <p class="text-base-content/60 text-xs font-medium uppercase tracking-wide m-0">KYC Complete</p>
                <p class="text-2xl font-bold text-base-content m-0"><?php echo $kyc_done; ?></p>
            </div>
        </div>
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-4 flex items-center gap-4">
            <div class="w-11 h-11 rounded-xl bg-yellow-100 flex items-center justify-center shrink-0">
                <i class="fas fa-clock text-yellow-600"></i>
            </div>
            <div>
                <p class="text-base-content/60 text-xs font-medium uppercase tracking-wide m-0">KYC Pending</p>
                <p class="text-2xl font-bold text-base-content m-0"><?php echo $kyc_pending; ?></p>
            </div>
        </div>
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-4 flex items-center gap-4">
            <div class="w-11 h-11 rounded-xl bg-blue-100 flex items-center justify-center shrink-0">
                <i class="fab fa-google text-blue-600"></i>
            </div>
            <div>
                <p class="text-base-content/60 text-xs font-medium uppercase tracking-wide m-0">Google Users</p>
                <p class="text-2xl font-bold text-base-content m-0"><?php echo $google_users; ?></p>
            </div>
        </div>
    </div>

    <!-- Users Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="flex items-center justify-between px-6 py-4 border-b border-base-300">
            <h2 class="font-semibold text-base-content m-0">All Users</h2>
        </div>
        <div class="p-4">
            <div class="overflow-x-auto">
                <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="dataTable" width="100%" cellspacing="0">
                    <thead>
                        <tr>
                            <th>ID</th><th>User Info</th><th>Contact</th><th>Personal Details</th>
                            <th>KYC</th><th>Login</th><th>Created</th><th>Actions</th>
                        </tr>
                    </thead>
                    <tfoot>
                        <tr>
                            <th>ID</th><th>User Info</th><th>Contact</th><th>Personal Details</th>
                            <th>KYC</th><th>Login</th><th>Created</th><th>Actions</th>
                        </tr>
                    </tfoot>
                    <tbody>
                        <?php if (!empty($users)): ?>
                            <?php foreach ($users as $user):
                                $kyc_complete = !empty($user->gender) && !empty($user->dob)
                                             && !empty($user->citizenship) && !empty($user->kyc_document);
                            ?>
                            <tr>
                                <th style="vertical-align:middle"><?php echo htmlspecialchars($user->id); ?></th>

                                <td style="vertical-align:middle">
                                    <div class="flex items-center gap-3">
                                        <?php if (!empty($user->profile_picture)): ?>
                                            <img src="<?php echo base_url('uploads/profile_pictures/'.$user->profile_picture); ?>"
                                                 alt="Profile" class="w-10 h-10 rounded-full object-cover border border-base-300 shrink-0">
                                        <?php else: ?>
                                            <div class="w-10 h-10 rounded-full bg-orange-100 flex items-center justify-center shrink-0">
                                                <i class="fas fa-user text-orange-500 text-sm"></i>
                                            </div>
                                        <?php endif; ?>
                                        <div>
                                            <p class="font-semibold text-sm text-base-content m-0"><?php echo htmlspecialchars($user->first_name.' '.$user->last_name); ?></p>
                                            <p class="text-xs text-base-content/50 m-0">@<?php echo htmlspecialchars($user->username); ?></p>
                                            <p class="text-xs text-base-content/50 m-0"><?php echo htmlspecialchars($user->email); ?></p>
                                        </div>
                                    </div>
                                </td>

                                <td style="vertical-align:middle">
                                    <div class="text-sm">
                                        <p class="m-0"><span class="font-medium text-base-content/70">Phone:</span> <?php echo !empty($user->phone) ? htmlspecialchars($user->phone) : '<span class="text-base-content/40">—</span>'; ?></p>
                                        <?php if (!empty($user->alternate_phone)): ?>
                                        <p class="m-0"><span class="font-medium text-base-content/70">Alt:</span> <?php echo htmlspecialchars($user->alternate_phone); ?></p>
                                        <?php endif; ?>
                                        <p class="m-0"><span class="font-medium text-base-content/70">Address:</span> <?php echo !empty($user->address) ? htmlspecialchars($user->address) : '<span class="text-base-content/40">—</span>'; ?></p>
                                    </div>
                                </td>

                                <td style="vertical-align:middle">
                                    <div class="text-sm">
                                        <p class="m-0"><span class="font-medium text-base-content/70">Gender:</span> <?php echo !empty($user->gender) ? htmlspecialchars($user->gender) : '<span class="text-base-content/40">—</span>'; ?></p>
                                        <p class="m-0"><span class="font-medium text-base-content/70">DOB:</span> <?php echo !empty($user->dob) ? htmlspecialchars($user->dob) : '<span class="text-base-content/40">—</span>'; ?></p>
                                        <p class="m-0"><span class="font-medium text-base-content/70">Citizenship:</span> <?php echo !empty($user->citizenship) ? htmlspecialchars($user->citizenship) : '<span class="text-base-content/40">—</span>'; ?></p>
                                    </div>
                                </td>

                                <td style="vertical-align:middle" class="text-center">
                                    <div class="flex items-center justify-center gap-2">
                                        <i class="fas <?php echo $kyc_complete ? 'fa-circle-check text-green-500' : 'fa-circle-xmark text-red-500'; ?> text-lg"
                                           title="<?php echo $kyc_complete ? 'KYC Complete' : 'KYC Incomplete'; ?>"></i>
                                        <?php if (!empty($user->kyc_document)): ?>
                                            <i class="fas fa-file-lines text-blue-400 text-sm" title="Document uploaded"></i>
                                        <?php endif; ?>
                                    </div>
                                </td>

                                <td style="vertical-align:middle" class="text-center">
                                    <?php if (!empty($user->google_id) || !empty($user->oauth_uid)): ?>
                                        <i class="fab fa-google text-red-500 text-lg" title="Google"></i>
                                    <?php else: ?>
                                        <i class="fas fa-envelope text-blue-500 text-lg" title="Email"></i>
                                    <?php endif; ?>
                                </td>

                                <td style="vertical-align:middle">
                                    <p class="text-sm m-0"><?php echo date('Y-m-d', strtotime($user->created_at)); ?></p>
                                    <p class="text-xs text-base-content/50 m-0"><?php echo date('H:i', strtotime($user->created_at)); ?></p>
                                </td>

                                <td style="vertical-align:middle" class="text-center">
                                    <div class="flex items-center justify-center gap-3">

                                        <!-- Message -->
                                        <a href="<?php echo site_url('admin/view_message?username='.urlencode($user->username).'&email='.urlencode($user->email).'&name='.urlencode($user->first_name.' '.$user->last_name).'&id='.urlencode($user->id)); ?>"
                                           title="Send Message" class="text-blue-400 hover:text-blue-600 transition-colors">
                                            <i class="far fa-envelope text-base"></i>
                                        </a>

                                        <!-- Edit — onclick opens modal, hx-get loads the form partial into #edit-modal-body -->
                                        <button type="button"
                                                title="Edit User"
                                                class="text-amber-400 hover:text-amber-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                                onclick="openEditModal()"
                                                hx-get="<?php echo base_url('admin/get_user_form/'.$user->id); ?>"
                                                hx-target="#edit-modal-body"
                                                hx-swap="innerHTML">
                                            <i class="far fa-pen-to-square text-base"></i>
                                        </button>

                                        <!-- Delete — hx-confirm triggers global SweetAlert2 handler; empty response removes this row -->
                                        <button type="button"
                                                title="Delete User"
                                                class="text-red-400 hover:text-red-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                                hx-post="<?php echo base_url('admin/delete_user/'.$user->id); ?>"
                                                hx-confirm="<?php echo htmlspecialchars($user->first_name.' '.$user->last_name); ?> will be permanently removed."
                                                hx-target="closest tr"
                                                hx-swap="delete">
                                            <i class="far fa-trash-can text-base"></i>
                                        </button>

                                        <!-- Start Project -->
                                        <a href="<?php echo site_url('admin/startnew?user_id='.$user->id); ?>"
                                           title="<?php echo $kyc_complete ? 'Start Project' : 'KYC Required'; ?>"
                                           class="text-green-400 hover:text-green-600 transition-colors <?php echo $kyc_complete ? '' : 'opacity-30 pointer-events-none'; ?>">
                                            <i class="fas fa-rocket text-base"></i>
                                        </a>

                                    </div>
                                </td>
                            </tr>
                            <?php endforeach; ?>
                        <?php else: ?>
                            <tr><td colspan="8" class="text-center py-8 text-base-content/40">No users found.</td></tr>
                        <?php endif; ?>
                    </tbody>
                </table>
            </div>
        </div>
    </div>

    <!-- EDIT USER MODAL -->
    <div id="edit-modal-overlay"
         onclick="if(event.target===this)closeEditModal()"
         class="fixed inset-0 z-[9999] flex items-center justify-center p-4"
         style="display:none;background:rgba(0,0,0,0.55)">

        <div class="bg-base-100 rounded-xl shadow-2xl w-full max-w-3xl flex flex-col overflow-hidden"
             style="max-height:90vh">

            <!-- Header -->
            <div class="flex items-center justify-between px-6 py-4 bg-gradient-to-r from-orange-500 to-orange-600 shrink-0">
                <div class="flex items-center gap-3">
                    <div class="w-8 h-8 rounded-lg bg-white/20 flex items-center justify-center">
                        <i class="fas fa-user-edit text-white text-sm"></i>
                    </div>
                    <h3 class="font-bold text-white text-base m-0">Edit User Details</h3>
                </div>
                <button type="button" onclick="closeEditModal()"
                        class="w-8 h-8 rounded-lg bg-white/20 hover:bg-white/30 flex items-center justify-center text-white border-0 cursor-pointer transition-colors">
                    <i class="fas fa-times text-sm"></i>
                </button>
            </div>

            <!-- Body — htmx loads the partial here; spinner shown until content arrives -->
            <div id="edit-modal-body" class="overflow-y-auto flex-1">
                <div class="p-10 flex justify-center">
                    <span class="loading loading-spinner loading-lg text-orange-500"></span>
                </div>
            </div>

            <!-- Footer -->
            <div class="flex items-center justify-end gap-3 px-6 py-4 border-t border-base-300 bg-base-100 shrink-0">
                <button type="button" onclick="closeEditModal()" class="btn btn-ghost btn-sm">Cancel</button>
                <button type="submit" form="edit-user-form"
                        class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                    <span id="save-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                    <i class="fas fa-save mr-1"></i> Update User
                </button>
            </div>

        </div>
    </div>

</div>

<?php start_js(); ?>
<script>
function openEditModal() {
    document.getElementById('edit-modal-body').innerHTML = '<div class="p-10 flex justify-center"><span class="loading loading-spinner loading-lg text-orange-500"></span></div>';
    document.getElementById('edit-modal-overlay').style.display = 'flex';
}
function closeEditModal() {
    document.getElementById('edit-modal-overlay').style.display = 'none';
}
$(document).ready(function () { $('#dataTable').DataTable(); });
</script>
<?php end_js(); ?>
