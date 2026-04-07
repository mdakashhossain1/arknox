<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<!--
  Banner Upload Form — loaded by htmx hx-trigger="load" into #upload-form-area.
  Pure PHP/HTML. No JavaScript. htmx handles submission and error display.
  On success: controller returns HX-Redirect → page reloads.
  On error:   controller returns error HTML fragment → swapped into #upload-error.
-->
<form hx-post="<?php echo base_url('ImageController/save_image'); ?>"
      hx-encoding="multipart/form-data"
      hx-target="#upload-error"
      hx-swap="innerHTML"
      hx-indicator="#upload-spinner">

    <div class="grid grid-cols-1 md:grid-cols-3 gap-x-5 gap-y-3">
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Choose Image</label>
            <input type="file" name="image" class="file-input file-input-bordered file-input-sm w-full"
                   accept=".jpg,.jpeg,.png,.gif" required>
            <p class="text-xs text-base-content/40 mt-1 m-0">Max 2MB &mdash; JPG, PNG, GIF</p>
        </div>
        <div>
            <label class="block text-xs font-medium text-base-content/70 mb-1">Image URL <span class="text-base-content/40">(optional)</span></label>
            <input type="url" name="url" class="input input-bordered input-sm w-full" placeholder="https://...">
        </div>
        <div class="flex items-end">
            <button type="submit" class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                <span id="upload-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                <i class="fas fa-upload mr-1"></i> Upload Image
            </button>
        </div>
    </div>

    <div id="upload-error" class="mt-3"></div>
</form>
