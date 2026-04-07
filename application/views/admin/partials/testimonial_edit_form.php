<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Edit Testimonial Form — loaded into #edit-modal-body via htmx GET. Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/update_testimonial/' . $testimonial['id']); ?>"
      hx-target="#edit-modal-body"
      hx-swap="innerHTML"
      hx-indicator="#save-spinner">
    <div class="p-6 flex flex-col gap-4">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Name</label>
            <input type="text" name="name" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($testimonial['name'] ?? ''); ?>" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Role</label>
            <input type="text" name="role" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($testimonial['role'] ?? ''); ?>" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Thumbnail URL</label>
            <input type="text" name="thumbnail_url" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($testimonial['thumbnail_url'] ?? ''); ?>" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Video URL</label>
            <input type="text" name="video_url" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($testimonial['video_url'] ?? ''); ?>" required>
        </div>
    </div>
</form>
