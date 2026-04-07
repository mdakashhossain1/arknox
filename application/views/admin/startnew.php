<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div>

    <!-- Page Header -->
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">New Project Order</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Create a new project order with payment schedule</p>
        </div>
    </div>

    <!-- Create Project Form -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-8" x-data="projectForm()">

        <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
            <div class="w-8 h-8 rounded-lg bg-orange-100 flex items-center justify-center">
                <i class="fas fa-plus text-orange-600 text-sm"></i>
            </div>
            <h2 class="font-semibold text-base-content m-0">Project Details</h2>
        </div>

        <div id="form-result"></div>

        <form id="projectForm"
              hx-post="<?php echo base_url('admin/save_project_order'); ?>"
              hx-target="#form-result"
              hx-swap="innerHTML"
              hx-indicator="#save-spinner"
              class="p-6">

            <div class="grid grid-cols-1 md:grid-cols-2 gap-x-5 gap-y-3">

                <!-- Username lookup -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Username</label>
                    <input type="text" name="username" placeholder="Enter username to lookup"
                           class="input input-bordered input-sm w-full"
                           hx-get="<?php echo base_url('admin/get_user_id_by_username'); ?>"
                           hx-trigger="change"
                           hx-target="#user-lookup-result"
                           hx-swap="innerHTML">
                    <div id="user-lookup-result" class="mt-0.5 min-h-[1.25rem]">
                        <?php if (!empty($selected_user_id)): ?>
                        <input type="hidden" name="user_id" value="<?php echo (int) $selected_user_id; ?>">
                        <span class="text-xs text-success"><i class="fas fa-check mr-1"></i>User ID: <?php echo (int) $selected_user_id; ?></span>
                        <?php else: ?>
                        <input type="hidden" name="user_id" value="">
                        <span class="text-xs text-base-content/40">Enter a username to auto-fill the User ID</span>
                        <?php endif; ?>
                    </div>
                </div>

                <!-- Project Name -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Project Name</label>
                    <input type="text" name="project_name" placeholder="Enter detailed project title"
                           class="input input-bordered input-sm w-full" required>
                </div>

                <!-- Project Purpose -->
                <div class="md:col-span-2">
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Project Purpose</label>
                    <textarea name="project_purpose" rows="2" class="textarea textarea-bordered textarea-sm w-full" required></textarea>
                </div>

                <!-- Project Status -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Project Status</label>
                    <select name="project_status" class="select select-bordered select-sm w-full" x-model="status" required>
                        <option value="active">Active</option>
                        <option value="pending">Pending</option>
                        <option value="hold">Hold</option>
                        <option value="inactive">Inactive</option>
                    </select>
                </div>

                <!-- Hold Note (conditional) -->
                <div x-show="status === 'hold'" x-cloak>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Hold Note</label>
                    <input type="text" name="hold_note" placeholder="Reason for hold"
                           class="input input-bordered input-sm w-full"
                           :required="status === 'hold'">
                </div>

                <!-- Start Date -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Start Date</label>
                    <input type="date" name="project_start_date" class="input input-bordered input-sm w-full"
                           x-model="startDate" required>
                </div>

                <!-- End Date -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">End Date</label>
                    <input type="date" name="project_end_date" class="input input-bordered input-sm w-full" required>
                </div>

                <!-- Project Price -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Project Price (₹)</label>
                    <div class="flex items-center input input-bordered input-sm w-full px-3 gap-1">
                        <span class="text-base-content/50 text-sm shrink-0">₹</span>
                        <input type="text" name="project_price" placeholder="e.g. 100000"
                               class="flex-1 bg-transparent outline-none text-sm"
                               x-model="projectPrice" required>
                    </div>
                </div>

                <!-- Mode of Payment -->
                <div>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Mode of Payment</label>
                    <select name="mode_of_payment" class="select select-bordered select-sm w-full" x-model="modeOfPayment" required>
                        <option value="cash">Cash</option>
                        <option value="cheque">Cheque</option>
                        <option value="upi">UPI</option>
                        <option value="bank_transfer">Bank Transfer</option>
                        <option value="paypal">PayPal</option>
                        <option value="btc">Bitcoin</option>
                        <option value="others">Others</option>
                    </select>
                </div>

                <!-- Custom Payment Method (conditional) -->
                <div x-show="modeOfPayment === 'others'" x-cloak>
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Custom Payment Method</label>
                    <input type="text" name="custom_payment_method" placeholder="Enter custom payment method"
                           class="input input-bordered input-sm w-full"
                           :required="modeOfPayment === 'others'">
                </div>

                <!-- Payment Structure -->
                <div class="md:col-span-2">
                    <label class="block text-xs font-medium text-base-content/70 mb-1">Payment Structure</label>
                    <textarea name="payment_structure" rows="2" class="textarea textarea-bordered textarea-sm w-full" required></textarea>
                </div>

            </div>

            <!-- Payment Schedule Generator -->
            <div class="mt-5 pt-4 border-t border-base-300">
                <p class="text-sm font-semibold text-base-content mb-3">
                    <i class="fas fa-calendar-check text-orange-500 mr-1"></i> Payment Schedule
                </p>

                <div class="bg-base-200 rounded-xl p-4 mb-3">
                    <div class="flex flex-wrap items-end gap-3">
                        <div class="flex-1 min-w-[130px]">
                            <label class="block text-xs font-medium text-base-content/70 mb-1">Interval Type</label>
                            <select name="period_type" class="select select-bordered select-sm w-full" x-model="periodType">
                                <option value="weeks">Weeks</option>
                                <option value="days">Days</option>
                                <option value="months">Months</option>
                            </select>
                        </div>
                        <div class="flex-1 min-w-[130px]">
                            <label class="block text-xs font-medium text-base-content/70 mb-1">No. of Installments</label>
                            <input type="number" min="1" max="60" placeholder="e.g. 4"
                                   class="input input-bordered input-sm w-full"
                                   x-model.number="numIntervals">
                        </div>
                        <button type="button"
                                class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm shrink-0"
                                @click="generateSchedule()">
                            <i class="fas fa-magic mr-1"></i> Generate Schedule
                        </button>
                    </div>
                </div>

                <!-- Generated Payment Rows -->
                <div class="space-y-2">
                    <template x-for="(row, i) in paymentRows" :key="i">
                        <div class="bg-base-200 rounded-xl p-3">
                            <div class="flex items-center justify-between mb-2">
                                <p class="text-xs font-semibold text-base-content/70 m-0" x-text="(i+1) + '. ' + (periodType.charAt(0).toUpperCase() + periodType.slice(1)) + ' Payment'"></p>
                                <button type="button" @click="removeRow(i)"
                                        class="text-red-400 hover:text-red-600 bg-transparent border-0 cursor-pointer p-0 leading-none">
                                    <i class="fas fa-times text-xs"></i>
                                </button>
                            </div>
                            <div class="grid grid-cols-2 sm:grid-cols-5 gap-2">
                                <div>
                                    <label class="block text-xs text-base-content/60 mb-1">Payment Date</label>
                                    <input type="date" name="payment_dates[]" class="input input-bordered input-sm w-full" :value="row.payment_date" required>
                                </div>
                                <div>
                                    <label class="block text-xs text-base-content/60 mb-1">Due Date</label>
                                    <input type="date" name="last_payment_dates[]" class="input input-bordered input-sm w-full" :value="row.last_payment_date" required>
                                </div>
                                <div>
                                    <label class="block text-xs text-base-content/60 mb-1">Amount (₹)</label>
                                    <input type="number" step="0.01" name="payment_amounts[]" class="input input-bordered input-sm w-full" :value="row.amount" required>
                                </div>
                                <div>
                                    <label class="block text-xs text-base-content/60 mb-1">Status</label>
                                    <select name="payment_status[]" class="select select-bordered select-sm w-full" required>
                                        <option value="pending">Pending</option>
                                        <option value="success">Success</option>
                                        <option value="hold">Hold</option>
                                    </select>
                                </div>
                                <div>
                                    <label class="block text-xs text-base-content/60 mb-1">Hold Note</label>
                                    <input type="text" name="hold_notes[]" placeholder="Optional" class="input input-bordered input-sm w-full">
                                </div>
                            </div>
                        </div>
                    </template>

                    <template x-if="paymentRows.length === 0">
                        <div class="text-center py-5 text-base-content/40 text-sm">
                            <i class="fas fa-calendar-plus text-2xl mb-1 block"></i>
                            No schedule yet — fill price &amp; start date, then click Generate.
                        </div>
                    </template>
                </div>
            </div>

            <div class="flex items-center justify-end gap-3 pt-4 mt-4 border-t border-base-300">
                <span class="text-xs text-base-content/40 mr-auto">
                    <i class="fas fa-info-circle mr-1"></i> Ensure all details are accurate before saving.
                </span>
                <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                    <span id="save-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                    <i class="fas fa-save mr-1"></i> Save Project Order
                </button>
            </div>

        </form>
    </div>

    <!-- Project Orders Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300">
            <h2 class="font-semibold text-base-content m-0">All Project Orders</h2>
        </div>
        <div class="p-4 overflow-x-auto">
            <table class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" id="projectsTable" width="100%" cellspacing="0">
                <thead>
                    <tr><th>ID</th><th>User</th><th>Project</th><th>Dates</th><th>Status</th><th>Price</th><th>Actions</th></tr>
                </thead>
                <tfoot>
                    <tr><th>ID</th><th>User</th><th>Project</th><th>Dates</th><th>Status</th><th>Price</th><th>Actions</th></tr>
                </tfoot>
                <tbody>
                <?php if (!empty($projects)): foreach ($projects as $p): ?>
                <tr>
                    <td style="vertical-align:middle"><?php echo $p['id']; ?></td>
                    <td style="vertical-align:middle" class="text-sm"><?php echo $p['user_id']; ?></td>
                    <td style="vertical-align:middle">
                        <p class="font-semibold text-sm m-0"><?php echo htmlspecialchars($p['project_name']); ?></p>
                        <p class="text-xs text-base-content/50 m-0"><?php echo htmlspecialchars($p['project_purpose'] ?? '—'); ?></p>
                    </td>
                    <td style="vertical-align:middle">
                        <p class="text-xs m-0"><span class="text-base-content/60">Start:</span> <?php echo $p['project_start_date']; ?></p>
                        <p class="text-xs m-0"><span class="text-base-content/60">End:</span> <?php echo $p['project_end_date']; ?></p>
                    </td>
                    <td style="vertical-align:middle">
                        <?php
                        $statusBadge = match($p['project_status'] ?? '') {
                            'active'   => 'badge-success',
                            'success'  => 'badge-info',
                            'hold'     => 'badge-warning',
                            'inactive' => 'badge-ghost',
                            default    => 'badge-neutral',
                        };
                        ?>
                        <span class="badge <?php echo $statusBadge; ?> badge-sm"><?php echo htmlspecialchars($p['project_status']); ?></span>
                    </td>
                    <td style="vertical-align:middle" class="text-sm">₹<?php echo number_format($p['project_price'], 0, '.', ','); ?></td>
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
                    <span id="edit-save-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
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
function projectForm() {
    return {
        status: 'active',
        modeOfPayment: 'cash',
        periodType: 'weeks',
        numIntervals: 4,
        projectPrice: '',
        startDate: '',
        paymentRows: [],

        generateSchedule() {
            const price = parseFloat(String(this.projectPrice).replace(/[^0-9.]/g, '')) || 0;
            const n = parseInt(this.numIntervals) || 0;
            const startDateStr = this.startDate;

            if (!price || !n || !startDateStr) {
                alert('Enter Project Price, Start Date, and Number of Installments first.');
                return;
            }

            const installment = price / n;
            this.paymentRows = [];
            let d = new Date(startDateStr);

            for (let i = 0; i < n; i++) {
                let end = new Date(d);
                if (this.periodType === 'weeks')       end.setDate(end.getDate() + 7);
                else if (this.periodType === 'months') end.setMonth(end.getMonth() + 1);
                else                                    end.setDate(end.getDate() + 1);

                this.paymentRows.push({
                    payment_date:      this.fmtDate(d),
                    last_payment_date: this.fmtDate(end),
                    amount:            installment.toFixed(2),
                });
                d = end;
            }
        },

        removeRow(i) { this.paymentRows.splice(i, 1); },

        fmtDate(d) {
            return d.getFullYear() + '-' +
                   String(d.getMonth() + 1).padStart(2, '0') + '-' +
                   String(d.getDate()).padStart(2, '0');
        }
    };
}
$(document).ready(function () { $('#projectsTable').DataTable(); });
</script>
<?php end_js(); ?>
