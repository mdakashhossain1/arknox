<?php defined('BASEPATH') or exit('No direct script access allowed'); ?>

<!--
  Edit User Form — loaded by htmx into #edit-modal-body.
  Pure PHP/HTML. No JavaScript. Pre-filled by the server.
  hx-post sends the form; hx-encoding handles file uploads.
-->
<form id="edit-user-form"
      hx-post="<?php echo base_url('admin/update_user/' . $user->id); ?>"
      hx-encoding="multipart/form-data"
      hx-target="#edit-modal-body"
      hx-swap="innerHTML"
      hx-indicator="#save-spinner">

    <div class="p-6">
        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">

            <!-- Basic Information -->
            <div>
                <p class="text-xs font-semibold text-orange-600 uppercase tracking-wide mb-3 m-0">Basic Information</p>
                <div class="space-y-3">
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">First Name</span></label>
                        <input type="text" class="input input-bordered input-sm w-full" name="first_name"
                               value="<?php echo htmlspecialchars($user->first_name ?? ''); ?>" required>
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Last Name</span></label>
                        <input type="text" class="input input-bordered input-sm w-full" name="last_name"
                               value="<?php echo htmlspecialchars($user->last_name ?? ''); ?>" required>
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Username</span></label>
                        <input type="text" class="input input-bordered input-sm w-full" name="username"
                               value="<?php echo htmlspecialchars($user->username ?? ''); ?>" required>
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Email</span></label>
                        <input type="email" class="input input-bordered input-sm w-full" name="email"
                               value="<?php echo htmlspecialchars($user->email ?? ''); ?>" required>
                    </div>
                </div>
            </div>

            <!-- Contact Information -->
            <div>
                <p class="text-xs font-semibold text-orange-600 uppercase tracking-wide mb-3 m-0">Contact Information</p>
                <div class="space-y-3">
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Phone</span></label>
                        <input type="text" class="input input-bordered input-sm w-full" name="phone"
                               value="<?php echo htmlspecialchars($user->phone ?? ''); ?>">
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Alternate Phone</span></label>
                        <input type="text" class="input input-bordered input-sm w-full" name="alternate_phone"
                               value="<?php echo htmlspecialchars($user->alternate_phone ?? ''); ?>">
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Address</span></label>
                        <textarea class="textarea textarea-bordered textarea-sm w-full" name="address" rows="3"><?php echo htmlspecialchars($user->address ?? ''); ?></textarea>
                    </div>
                </div>
            </div>

            <!-- Personal Details -->
            <div>
                <p class="text-xs font-semibold text-orange-600 uppercase tracking-wide mb-3 m-0">Personal Details</p>
                <div class="space-y-3">
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Gender</span></label>
                        <select class="select select-bordered select-sm w-full" name="gender">
                            <option value="">Select Gender</option>
                            <option value="Male"   <?php echo ($user->gender ?? '') === 'Male'   ? 'selected' : ''; ?>>Male</option>
                            <option value="Female" <?php echo ($user->gender ?? '') === 'Female' ? 'selected' : ''; ?>>Female</option>
                            <option value="Other"  <?php echo ($user->gender ?? '') === 'Other'  ? 'selected' : ''; ?>>Other</option>
                        </select>
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Date of Birth</span></label>
                        <input type="date" class="input input-bordered input-sm w-full" name="dob"
                               value="<?php echo htmlspecialchars($user->dob ?? ''); ?>">
                    </div>
                    <div>
                        <label class="label py-0.5"><span class="label-text text-xs font-medium">Citizenship</span></label>
                        <input type="text" class="input input-bordered input-sm w-full" name="citizenship"
                               value="<?php echo htmlspecialchars($user->citizenship ?? ''); ?>">
                    </div>
                </div>
            </div>

            <!-- Account Settings -->
            <div>
                <p class="text-xs font-semibold text-orange-600 uppercase tracking-wide mb-3 m-0">Account Settings</p>
                <div class="bg-base-200 rounded-xl p-4 border border-base-300">
                    <label class="flex items-start gap-3 cursor-pointer">
                        <input type="checkbox" class="toggle toggle-warning toggle-sm mt-0.5"
                               name="profile_locked" value="1"
                               <?php echo !empty($user->profile_locked) ? 'checked' : ''; ?>>
                        <div>
                            <p class="font-semibold text-sm text-base-content m-0">Lock Profile</p>
                            <p class="text-xs text-base-content/50 mt-0.5 m-0">
                                <i class="fas fa-info-circle mr-1"></i>User won't be able to edit their information.
                            </p>
                        </div>
                    </label>
                </div>
            </div>

        </div>

        <!-- Documents & Images -->
        <div class="mt-6 pt-5 border-t border-base-300">
            <p class="text-xs font-semibold text-orange-600 uppercase tracking-wide mb-4 m-0">Documents &amp; Images</p>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6">

                <!-- Profile Picture -->
                <div>
                    <label class="label py-0.5"><span class="label-text text-xs font-medium">Profile Picture</span></label>
                    <input type="file" class="file-input file-input-bordered file-input-sm w-full" name="profile_picture" accept="image/*">

                    <?php if (!empty($user->profile_picture)): ?>
                    <div class="mt-2 rounded-xl overflow-hidden border border-base-300">
                        <img src="<?php echo base_url('uploads/profile_pictures/' . $user->profile_picture); ?>"
                             alt="Profile Picture" class="w-full h-40 object-cover">
                        <div class="p-2 flex items-center justify-between bg-base-100">
                            <span class="text-xs text-base-content/50 truncate mr-2"><?php echo htmlspecialchars($user->profile_picture); ?></span>
                            <a href="<?php echo base_url('uploads/profile_pictures/' . $user->profile_picture); ?>"
                               target="_blank" class="btn btn-xs btn-ghost" title="View">
                                <i class="fas fa-eye"></i>
                            </a>
                        </div>
                    </div>
                    <label class="flex items-center gap-2 mt-2 cursor-pointer">
                        <input type="checkbox" name="remove_profile_picture" value="1" class="checkbox checkbox-error checkbox-sm">
                        <span class="text-xs text-error">Remove profile picture on save</span>
                    </label>
                    <?php endif; ?>
                </div>

                <!-- KYC Document -->
                <div>
                    <label class="label py-0.5"><span class="label-text text-xs font-medium">KYC Document</span></label>
                    <input type="file" class="file-input file-input-bordered file-input-sm w-full" name="kyc_document" accept=".pdf,.jpg,.jpeg,.png,.doc,.docx">

                    <?php if (!empty($user->kyc_document)):
                        $kyc_ext = strtolower(pathinfo($user->kyc_document, PATHINFO_EXTENSION));
                        $kyc_url = base_url('uploads/kyc_documents/' . $user->kyc_document);
                    ?>
                    <div class="mt-2 rounded-xl overflow-hidden border border-base-300">
                        <?php if (in_array($kyc_ext, ['jpg','jpeg','png','gif'])): ?>
                            <img src="<?php echo $kyc_url; ?>" alt="KYC Document" class="w-full h-40 object-cover">
                        <?php else: ?>
                            <div class="flex items-center justify-center gap-3 h-32 bg-base-200">
                                <?php if ($kyc_ext === 'pdf'): ?>
                                    <i class="fas fa-file-pdf text-error fa-3x"></i>
                                <?php elseif (in_array($kyc_ext, ['doc','docx'])): ?>
                                    <i class="fas fa-file-word text-blue-500 fa-3x"></i>
                                <?php else: ?>
                                    <i class="fas fa-file text-base-content/40 fa-3x"></i>
                                <?php endif; ?>
                                <p class="text-sm font-medium m-0"><?php echo strtoupper($kyc_ext); ?> Document</p>
                            </div>
                        <?php endif; ?>
                        <div class="p-2 flex items-center justify-between bg-base-100">
                            <span class="text-xs text-base-content/50 truncate mr-2"><?php echo htmlspecialchars($user->kyc_document); ?></span>
                            <a href="<?php echo $kyc_url; ?>" target="_blank" class="btn btn-xs btn-ghost" title="View">
                                <i class="fas fa-eye"></i>
                            </a>
                        </div>
                    </div>

                    <label class="flex items-center gap-2 mt-2 cursor-pointer">
                        <input type="checkbox" name="remove_kyc_document" value="1" class="checkbox checkbox-error checkbox-sm">
                        <span class="text-xs text-error">Remove KYC document on save</span>
                    </label>

                    <!-- Delete KYC immediately — hx-confirm triggers global SweetAlert2 handler -->
                    <div class="mt-2">
                        <button type="button"
                                class="btn btn-xs btn-outline btn-error"
                                hx-post="<?php echo base_url('admin/delete_kyc_document/' . $user->id); ?>"
                                hx-confirm="This will permanently delete the KYC document and unlock the user profile for editing.">
                            <i class="fas fa-trash mr-1"></i> Delete KYC Now
                        </button>
                    </div>
                    <?php endif; ?>
                </div>

            </div>
        </div>

    </div><!-- /p-6 -->
</form>
