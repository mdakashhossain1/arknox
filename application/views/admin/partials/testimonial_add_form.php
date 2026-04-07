<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Add Testimonial Form — loaded via hx-trigger="load". Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/add_testimonial'); ?>"
      hx-target="#testimonial-add-error"
      hx-swap="innerHTML"
      hx-indicator="#testimonial-add-spinner">
    <div class="grid grid-cols-1 md:grid-cols-2 gap-x-5 gap-y-3">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Name</label>
            <input type="text" name="name" class="input input-bordered input-sm w-full" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Role</label>
            <input type="text" name="role" class="input input-bordered input-sm w-full" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Thumbnail URL</label>
            <input type="text" name="thumbnail_url" class="input input-bordered input-sm w-full" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Video URL</label>
            <input type="text" name="video_url" class="input input-bordered input-sm w-full" required>
        </div>
        <div class="md:col-span-2 flex justify-end">
            <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                <span id="testimonial-add-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                <i class="fas fa-plus mr-1"></i> Add Testimonial
            </button>
        </div>
    </div>
    <div id="testimonial-add-error" class="mt-2"></div>
</form>
