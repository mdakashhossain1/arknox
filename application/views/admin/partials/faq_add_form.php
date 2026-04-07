<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Add FAQ Form — loaded via hx-trigger="load". Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/add_faq'); ?>"
      hx-target="#faq-add-error"
      hx-swap="innerHTML"
      hx-indicator="#faq-add-spinner">
    <div class="grid grid-cols-1 md:grid-cols-2 gap-x-5 gap-y-3">
        <div class="md:col-span-2">
            <label class="block text-xs font-medium text-base-content/70 mb-1">Question</label>
            <input type="text" name="question" class="input input-bordered input-sm w-full" required>
        </div>
        <div class="md:col-span-2">
            <label class="block text-xs font-medium text-base-content/70 mb-1">Answer</label>
            <textarea name="answer" rows="3" class="textarea textarea-bordered textarea-sm w-full" required></textarea>
        </div>
        <div class="md:col-span-2 flex justify-end">
            <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                <span id="faq-add-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                <i class="fas fa-plus mr-1"></i> Add FAQ
            </button>
        </div>
    </div>
    <div id="faq-add-error" class="mt-2"></div>
</form>
