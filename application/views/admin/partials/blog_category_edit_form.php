<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Edit Blog Category Form — loaded into #edit-modal-body via htmx GET. Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/update_blog_category/' . $category['id']); ?>"
      hx-target="#edit-modal-body"
      hx-swap="innerHTML"
      hx-indicator="#save-spinner">
    <div class="p-6 flex flex-col gap-4">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Name</label>
            <input type="text" name="name" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($category['name'] ?? ''); ?>" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Slug</label>
            <input type="text" name="slug" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($category['slug'] ?? ''); ?>">
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Description</label>
            <input type="text" name="description" class="input input-bordered input-sm w-full"
                   value="<?php echo htmlspecialchars($category['description'] ?? ''); ?>">
        </div>
    </div>
</form>
