<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<!--
  Edit Project Form — loaded by htmx into #edit-modal-body.
  Pure PHP/HTML. No JavaScript. Pre-filled by the server.
  price field uses a single input; controller strips non-numeric chars before saving.
-->
<form id="edit-project-form"
      hx-post="<?php echo base_url('admin/update_project_order'); ?>"
      hx-target="#edit-modal-body"
      hx-swap="innerHTML"
      hx-indicator="#save-spinner">

    <input type="hidden" name="project_id" value="<?php echo (int) $project->id; ?>">

    <div class="p-6">
        <div class="grid grid-cols-1 md:grid-cols-2 gap-5">

            <!-- Project Name -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Project Name</span></label>
                <input type="text" class="input input-bordered input-sm w-full" name="project_name"
                       value="<?php echo htmlspecialchars($project->project_name ?? ''); ?>" required>
            </div>

            <!-- Project Purpose -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Project Purpose</span></label>
                <input type="text" class="input input-bordered input-sm w-full" name="project_purpose"
                       value="<?php echo htmlspecialchars($project->project_purpose ?? ''); ?>" required>
            </div>

            <!-- Project Status -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Project Status</span></label>
                <select class="select select-bordered select-sm w-full" name="project_status" required>
                    <option value="" disabled <?php echo empty($project->project_status) ? 'selected' : ''; ?>>Select status</option>
                    <option value="pending"  <?php echo ($project->project_status ?? '') === 'pending'  ? 'selected' : ''; ?>>Pending</option>
                    <option value="success"  <?php echo ($project->project_status ?? '') === 'success'  ? 'selected' : ''; ?>>Success</option>
                    <option value="hold"     <?php echo ($project->project_status ?? '') === 'hold'     ? 'selected' : ''; ?>>Hold</option>
                </select>
            </div>

            <!-- Hold Note -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Hold Note</span></label>
                <input type="text" class="input input-bordered input-sm w-full" name="hold_note"
                       value="<?php echo htmlspecialchars($project->hold_note ?? ''); ?>">
            </div>

            <!-- Start Date -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Start Date</span></label>
                <input type="date" class="input input-bordered input-sm w-full" name="project_start_date"
                       value="<?php echo htmlspecialchars($project->project_start_date ?? ''); ?>" required>
            </div>

            <!-- End Date -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">End Date</span></label>
                <input type="date" class="input input-bordered input-sm w-full" name="project_end_date"
                       value="<?php echo htmlspecialchars($project->project_end_date ?? ''); ?>" required>
            </div>

            <!-- Project Price -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Project Price (₹)</span></label>
                <div class="flex items-center input input-bordered input-sm w-full px-3 gap-1">
                    <span class="text-base-content/50 text-sm shrink-0">₹</span>
                    <input type="text" name="project_price" class="flex-1 bg-transparent outline-none text-sm"
                           placeholder="e.g. 100000"
                           value="<?php echo htmlspecialchars($project->project_price ?? ''); ?>" required>
                </div>
                <p class="text-xs text-base-content/40 mt-1 m-0">Enter numeric value only</p>
            </div>

            <!-- Mode of Payment -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Mode of Payment</span></label>
                <input type="text" class="input input-bordered input-sm w-full" name="mode_of_payment"
                       value="<?php echo htmlspecialchars($project->mode_of_payment ?? ''); ?>" required>
            </div>

            <!-- Custom Payment Method -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Custom Payment Method</span></label>
                <input type="text" class="input input-bordered input-sm w-full" name="custom_payment_method"
                       value="<?php echo htmlspecialchars($project->custom_payment_method ?? ''); ?>">
            </div>

            <!-- Payment Structure -->
            <div>
                <label class="label py-0.5"><span class="label-text text-xs font-medium">Payment Structure</span></label>
                <input type="text" class="input input-bordered input-sm w-full" name="payment_structure"
                       value="<?php echo htmlspecialchars($project->payment_structure ?? ''); ?>" required>
            </div>

        </div>
    </div>
</form>
