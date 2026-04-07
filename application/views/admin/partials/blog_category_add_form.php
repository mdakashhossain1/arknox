<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>
<!-- Add Blog Category Form — loaded via hx-trigger="load". Pure PHP/HTML, no JS. -->
<form hx-post="<?php echo base_url('admin/save_blog_category'); ?>"
      hx-target="#blog-category-add-error"
      hx-swap="innerHTML"
      hx-indicator="#blog-category-add-spinner">
    <div class="grid grid-cols-1 md:grid-cols-3 gap-x-5 gap-y-3">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Name</label>
            <input type="text" name="name" class="input input-bordered input-sm w-full" required>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Slug <span class="text-base-content/40">(optional)</span></label>
            <input type="text" name="slug" class="input input-bordered input-sm w-full">
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Description</label>
            <input type="text" name="description" class="input input-bordered input-sm w-full">
        </div>
        <div class="md:col-span-3 flex justify-end">
            <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                <span id="blog-category-add-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                <i class="fas fa-plus mr-1"></i> Add Category
            </button>
        </div>
    </div>
    <div id="blog-category-add-error" class="mt-2"></div>
</form>
