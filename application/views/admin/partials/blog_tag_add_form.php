<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Add Blog Tag Form — loaded via hx-trigger="load". Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/save_blog_tag'); ?>"
      hx-target="#blog-tag-add-error"
      hx-swap="innerHTML"
      hx-indicator="#blog-tag-add-spinner">
    <div class="grid grid-cols-1 md:grid-cols-3 gap-x-5 gap-y-3">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Name</label>
            <input type="text" name="name" class="input input-bordered input-sm w-full" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Slug <span class="text-base-content/40">(optional)</span></label>
            <input type="text" name="slug" class="input input-bordered input-sm w-full">
        </div>
        <div class="flex items-end">
            <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                <span id="blog-tag-add-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                <i class="fas fa-plus mr-1"></i> Add Tag
            </button>
        </div>
    </div>
    <div id="blog-tag-add-error" class="mt-2"></div>
</form>
