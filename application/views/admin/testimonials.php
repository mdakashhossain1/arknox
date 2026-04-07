<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<div x-data="{ open: false }">
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6">
        <div>
            <h1 class="text-2xl font-bold text-base-content">Testimonials</h1>
            <p class="text-base-content/60 text-sm mt-0.5">Add and manage client testimonials</p>
        </div>
    </div>

    <!-- Add Form -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300 flex items-center gap-3">
            <div class="w-8 h-8 rounded-lg bg-orange-100 flex items-center justify-center shrink-0"><i class="fas fa-plus text-orange-600 text-sm"></i></div>
            <h2 class="font-semibold text-base-content m-0">Add Testimonial</h2>
        </div>
        <div class="p-6">
            <div id="testimonial-add-form-area"
                 hx-get="<?php echo base_url('admin/testimonial_add_form'); ?>"
                 hx-trigger="load"
                 hx-swap="innerHTML">
                <div class="flex justify-center py-4">
                    <span class="loading loading-spinner loading-md text-orange-500"></span>
                </div>
            </div>
        </div>
    </div>

    <!-- Table -->
    <div class="bg-base-100 rounded-xl border border-base-300 shadow-sm mb-6">
        <div class="px-6 py-4 border-b border-base-300"><h2 class="font-semibold text-base-content m-0">All Testimonials</h2></div>
        <div class="p-4 overflow-x-auto">
            <table id="testimonialTable" class="table border-collapse border border-base-300 [&_th]:border [&_th]:border-base-300 [&_td]:border [&_td]:border-base-300 [&_thead_th]:bg-base-200 [&_thead_th]:text-xs [&_thead_th]:font-semibold [&_thead_th]:uppercase [&_thead_th]:tracking-wide" width="100%" cellspacing="0">
                <thead><tr><th>ID</th><th>Name</th><th>Role</th><th>Thumbnail</th><th>Video</th><th>Actions</th></tr></thead>
                <tbody>
                    <?php foreach ($testimonials as $t): ?>
                    <tr>
                        <td style="vertical-align:middle"><?php echo $t['id']; ?></td>
                        <td style="vertical-align:middle"><?php echo htmlspecialchars($t['name']); ?></td>
                        <td style="vertical-align:middle"><?php echo htmlspecialchars($t['role']); ?></td>
                        <td style="vertical-align:middle"><img src="<?php echo htmlspecialchars($t['thumbnail_url']); ?>" width="80" class="rounded"></td>
                        <td style="vertical-align:middle"><a href="<?php echo htmlspecialchars($t['video_url']); ?>" target="_blank" class="text-blue-500 hover:underline text-xs">View</a></td>
                        <td style="vertical-align:middle" class="text-center">
                            <div class="flex items-center justify-center gap-3">
                                <button type="button" title="Edit" class="text-amber-400 hover:text-amber-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                        @click="open = true"
                                        hx-get="<?php echo base_url('admin/testimonial_edit_form/' . $t['id']); ?>"
                                        hx-target="#edit-modal-body"
                                        hx-swap="innerHTML">
                                    <i class="far fa-pen-to-square text-base"></i>
                                </button>
                                <button type="button" title="Delete" class="text-red-400 hover:text-red-600 transition-colors bg-transparent border-0 p-0 cursor-pointer"
                                        hx-post="<?php echo base_url('admin/delete_testimonial/' . $t['id']); ?>"
                                        hx-target="closest tr"
                                        hx-swap="outerHTML"
                                        hx-confirm="Are you sure you want to delete this testimonial?">
                                    <i class="far fa-trash-can text-base"></i>
                                </button>
                            </div>
                        </td>
                    </tr>
                    <?php endforeach; ?>
                </tbody>
            </table>
        </div>
    </div>

    <!-- Edit Modal -->
    <div x-show="open"
         x-cloak
         @click.self="open = false"
         class="fixed inset-0 z-[9999] flex items-center justify-center p-4"
         style="background:rgba(0,0,0,0.55)">
        <div class="bg-base-100 rounded-xl shadow-2xl w-full max-w-lg flex flex-col overflow-hidden">
            <div class="flex items-center justify-between px-6 py-4 bg-gradient-to-r from-orange-500 to-orange-600 shrink-0">
                <div class="flex items-center gap-3">
                    <div class="w-8 h-8 rounded-lg bg-white/20 flex items-center justify-center"><i class="fas fa-edit text-white text-sm"></i></div>
                    <h3 class="font-bold text-white text-base m-0">Edit Testimonial</h3>
                </div>
                <button type="button" @click="open = false"
                        class="w-8 h-8 rounded-lg bg-white/20 hover:bg-white/30 flex items-center justify-center text-white border-0 cursor-pointer transition-colors">
                    <i class="fas fa-times text-sm"></i>
                </button>
            </div>
            <div id="edit-modal-body" class="overflow-y-auto">
                <div class="flex justify-center p-10">
                    <span class="loading loading-spinner loading-lg text-orange-500"></span>
                </div>
            </div>
            <div class="flex items-center justify-end gap-3 px-6 py-4 border-t border-base-300 shrink-0">
                <button type="button" @click="open = false" class="btn btn-ghost btn-sm">Cancel</button>
                <button type="button"
                        onclick="document.querySelector('#edit-modal-body form').requestSubmit()"
                        class="btn btn-sm bg-orange-600 hover:bg-orange-700 text-white border-0 shadow-sm">
                    <span id="save-spinner" class="htmx-indicator loading loading-spinner loading-xs mr-1"></span>
                    <i class="fas fa-save mr-1"></i> Update
                </button>
            </div>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>$(document).ready(function () { $('#testimonialTable').DataTable(); });</script>
<?php end_js(); ?>
