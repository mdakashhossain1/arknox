<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Edit FAQ Form — loaded into #edit-modal-body via htmx GET. Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/update_faq/' . $faq['id']); ?>"
      hx-target="#edit-modal-body"
      hx-swap="innerHTML"
      hx-indicator="#save-spinner">
    <div class="p-6 flex flex-col gap-4">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Question</label>
            <input type="text" name="question" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($faq['question'] ?? ''); ?>" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Answer</label>
            <textarea name="answer" class="textarea textarea-bordered textarea-sm w-full" rows="4" required><?php echo htmlspecialchars($faq['answer'] ?? ''); ?></textarea>
        </div>
    </div>
</form>
