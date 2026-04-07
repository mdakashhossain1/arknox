<?php defined('BASEPATH') or exit('No direct script access allowed');
$total = !empty($projects) ? count($projects) : 0;
?>
<div>

    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Active Projects</h1>
            <p class="text-base-content/60 text-sm mt-0.5">All currently active project orders</p>
        </div>
    </div>

    <!-- Stat -->
    <div class="grid grid-cols-2 lg:grid-cols-4 gap-4 mb-6">
        <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm p-4 flex items-center gap-4">
            <div class="w-11 h-11 rounded-xl bg-green-100 flex items-center justify-center shrink-0">
                <i class="fas fa-rocket text-green-600"></i>
            </div>
            <div>
                <p class="text-base-content/60 text-xs font-medium uppercase tracking-wide m-0">Active Projects</p>
                <p class="text-2xl font-bold text-base-content m-0"><?php echo $total; ?></p>
            </div>
        </div>
    </div>

    <!-- Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300">
            <h2 class="font-semibold text-base-content m-0">Active Projects</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="projectsTable" width="100%" cellspacing="0">
                <thead><tr><th>ID</th><th>Project</th><th>Dates</th><th>Status</th><th>Price</th><th>Payment</th><th>Actions</th></tr></thead>
                <tfoot><tr><th>ID</th><th>Project</th><th>Dates</th><th>Status</th><th>Price</th><th>Payment</th><th>Actions</th></tr></tfoot>
                <tbody>
                <?php if (!empty($projects)): foreach ($projects as $p): ?>
                <tr>
                    <td style="vertical-align:middle"><?php echo $p['id']; ?></td>
                    <td style="vertical-align:middle">
                        <p class="font-semibold text-sm m-0"><?php echo htmlspecialchars($p['project_name']); ?></p>
                        <p class="text-xs text-base-content/50 m-0"><?php echo htmlspecialchars($p['project_purpose'] ?? '—'); ?></p>
                    </td>
                    <td style="vertical-align:middle">
                        <p class="text-xs m-0"><span class="text-base-content/60">Start:</span> <?php echo $p['project_start_date']; ?></p>
                        <p class="text-xs m-0"><span class="text-base-content/60">End:</span> <?php echo $p['project_end_date']; ?></p>
                    </td>
                    <td style="vertical-align:middle">
                        <span class="badge badge-success badge-sm"><?php echo htmlspecialchars($p['project_status']); ?></span>
                    </td>
                    <td style="vertical-align:middle" class="text-sm">₹<?php echo number_format($p['project_price'], 0, '.', ','); ?></td>
                    <td style="vertical-align:middle" class="text-sm"><?php echo htmlspecialchars($p['mode_of_payment']); ?></td>
                    <td style="vertical-align:middle" class="text-center">
                        <div class="flex items-center justify-center gap-3">
                            <button type="button" title="Edit Project"
                                    class="text-amber-400 hover:text-amber-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                    onclick="openEditModal()"
                                    hx-get="<?php echo base_url('admin/get_project_form/'.$p['id']); ?>"
                                    hx-target="#edit-modal-body"
                                    hx-swap="innerHTML">
                                <i class="far fa-pen-to-square text-base"></i>
                            </button>
                            <button type="button" title="Delete Project"
                                    class="text-red-400 hover:text-red-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                    hx-post="<?php echo base_url('admin/delete_project_order/'.$p['id']); ?>"
                                    hx-confirm="Delete &quot;<?php echo htmlspecialchars($p['project_name'], ENT_QUOTES); ?>&quot;? This cannot be undone."
                                    hx-target="closest tr"
                                    hx-swap="delete">
                                <i class="far fa-trash-can text-base"></i>
                            </button>
                        </div>
                    </td>
                </tr>
                <?php endforeach; endif; ?>
                </tbody>
            </table>
        </div>
    </div>

    <!-- Edit Modal -->
    <div id="edit-modal-overlay"
         onclick="if(event.target===this)closeEditModal()"
         class="fixed inset-0 z-[9999] flex items-center justify-center p-4"
         style="display:none;background:rgba(0,0,0,0.55)">
        <div class="bg-base-100 rounded-xl shadow-2xl w-full max-w-3xl flex flex-col overflow-hidden" style="max-height:90vh">
            <div class="flex items-center justify-between px-6 py-4 bg-gradient-to-r from-orange-500 to-orange-600 shrink-0">
                <div class="flex items-center gap-3">
                    <div class="w-8 h-8 rounded-lg bg-white/20 flex items-center justify-center"><i class="fas fa-edit text-white text-sm"></i></div>
                    <h3 class="font-bold text-white text-base m-0">Edit Project</h3>
                </div>
                <button type="button" onclick="closeEditModal()" class="w-8 h-8 rounded-lg bg-white/20 hover:bg-white/30 flex items-center justify-center text-white border-0 cursor-pointer transition-colors">
                    <i class="fas fa-times text-sm"></i>
                </button>
            </div>
            <div id="edit-modal-body" class="overflow-y-auto flex-1">
                <div class="p-10 flex justify-center"><span class="loading loading-spinner loading-lg text-orange-500"></span></div>
            </div>
            <div class="flex items-center justify-end gap-3 px-6 py-4 border-t border-base-300 bg-base-100 shrink-0">
                <button type="button" onclick="closeEditModal()" class="btn btn-ghost btn-sm">Cancel</button>
                <button type="submit" form="edit-project-form" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                    <span id="save-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                    <i class="fas fa-save mr-1"></i> Save Changes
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
$(document).ready(function () { $('#projectsTable').DataTable(); });
</script>
<?php end_js(); ?>
