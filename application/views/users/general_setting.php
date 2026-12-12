<!-- User General Settings -->

<!-- Page Heading -->
<div class="d-flex justify-content-between align-items-center mb-4">
    <div>
        <h1 class="h3 mb-0">User Details</h1>
        <p class="text-muted mb-0">Details of the user logged in with the current session.</p>
    </div>
    <a href="<?php echo base_url('users/profile_picture_update'); ?>" class="btn btn-primary btn-sm">
        <i class="fas fa-camera me-1"></i>Update Profile Picture
    </a>
</div>

<!-- Profile Completion Guide -->
<?php
$personalComplete = !empty($user['first_name']) && !empty($user['last_name']) &&
                   !empty($user['phone']) && !empty($user['dob']) &&
                   !empty($user['citizenship']) && !empty($user['address']);
$securityComplete = !empty($user['kyc_document']);

$totalSteps = 4;
$completedSteps = 0;
if (!empty($user['profile_picture'])) $completedSteps++;
if ($personalComplete) $completedSteps++;
if (!empty($user['kyc_document'])) $completedSteps++;
if ($securityComplete) $completedSteps++;

$progressPercentage = ($completedSteps / $totalSteps) * 100;
?>

<!-- Section Header -->
<div class="mb-4">
    <h5 class="text-dark mb-1"><i class="fas fa-tasks me-2"></i>Complete Your Profile Setup</h5>
    <p class="text-muted mb-0">Follow these steps to complete your profile and unlock all features</p>
</div>

<!-- Progress Indicator -->
<div class="mb-4">
    <div class="d-flex justify-content-between align-items-center mb-2">
        <small class="text-muted">Overall Progress</small>
        <small class="fw-bold text-dark"><?php echo $completedSteps; ?>/<?php echo $totalSteps; ?> Completed (<?php echo round($progressPercentage); ?>%)</small>
    </div>
    <div class="progress" style="height: 6px;">
        <div class="progress-bar bg-success" role="progressbar" style="width: <?php echo $progressPercentage; ?>%;" aria-valuenow="<?php echo $progressPercentage; ?>" aria-valuemin="0" aria-valuemax="100"></div>
    </div>
</div>

<!-- Step Cards -->
<div class="row g-3 mb-4">
    <!-- Step 1: Profile Picture -->
    <div class="col-md-6 col-lg-3">
        <div class="card h-100 border <?php echo !empty($user['profile_picture']) ? 'border-success' : 'border-secondary'; ?>">
            <div class="card-body text-center p-3">
                <div class="mb-3">
                    <span class="badge rounded-pill <?php echo !empty($user['profile_picture']) ? 'bg-success' : 'bg-secondary'; ?> mb-2">
                        Step 1
                    </span>
                </div>
                <div class="mb-3">
                    <?php if (!empty($user['profile_picture'])): ?>
                        <i class="fas fa-check-circle text-success fa-3x"></i>
                    <?php else: ?>
                        <i class="far fa-circle text-secondary fa-3x"></i>
                    <?php endif; ?>
                </div>
                <h6 class="fw-bold mb-2">Profile Picture</h6>
                <p class="small text-muted mb-2">Upload a clear photo for face verification</p>
                <span class="badge <?php echo !empty($user['profile_picture']) ? 'bg-success' : 'bg-warning text-dark'; ?> mt-2">
                    <?php echo !empty($user['profile_picture']) ? 'Completed' : 'Pending'; ?>
                </span>
            </div>
        </div>
    </div>

    <!-- Step 2: Personal Information -->
    <div class="col-md-6 col-lg-3">
        <div class="card h-100 border <?php echo $personalComplete ? 'border-success' : 'border-secondary'; ?>">
            <div class="card-body text-center p-3">
                <div class="mb-3">
                    <span class="badge rounded-pill <?php echo $personalComplete ? 'bg-success' : 'bg-secondary'; ?> mb-2">
                        Step 2
                    </span>
                </div>
                <div class="mb-3">
                    <?php if ($personalComplete): ?>
                        <i class="fas fa-check-circle text-success fa-3x"></i>
                    <?php else: ?>
                        <i class="far fa-circle text-secondary fa-3x"></i>
                    <?php endif; ?>
                </div>
                <h6 class="fw-bold mb-2">Personal Information</h6>
                <p class="small text-muted mb-2">Complete basic details and verify phone</p>
                <span class="badge <?php echo $personalComplete ? 'bg-success' : 'bg-warning text-dark'; ?> mt-2">
                    <?php echo $personalComplete ? 'Completed' : 'Pending'; ?>
                </span>
            </div>
        </div>
    </div>

    <!-- Step 3: KYC Document -->
    <div class="col-md-6 col-lg-3">
        <div class="card h-100 border <?php echo !empty($user['kyc_document']) ? 'border-success' : 'border-secondary'; ?>">
            <div class="card-body text-center p-3">
                <div class="mb-3">
                    <span class="badge rounded-pill <?php echo !empty($user['kyc_document']) ? 'bg-success' : 'bg-secondary'; ?> mb-2">
                        Step 3
                    </span>
                </div>
                <div class="mb-3">
                    <?php if (!empty($user['kyc_document'])): ?>
                        <i class="fas fa-check-circle text-success fa-3x"></i>
                    <?php else: ?>
                        <i class="far fa-circle text-secondary fa-3x"></i>
                    <?php endif; ?>
                </div>
                <h6 class="fw-bold mb-2">KYC Document</h6>
                <p class="small text-muted mb-2">Upload government ID for verification</p>
                <span class="badge <?php echo !empty($user['kyc_document']) ? 'bg-success' : 'bg-warning text-dark'; ?> mt-2">
                    <?php echo !empty($user['kyc_document']) ? 'Verified' : 'Pending'; ?>
                </span>
            </div>
        </div>
    </div>

    <!-- Step 4: Account Security -->
    <div class="col-md-6 col-lg-3">
        <div class="card h-100 border <?php echo $securityComplete ? 'border-success' : 'border-secondary'; ?>">
            <div class="card-body text-center p-3">
                <div class="mb-3">
                    <span class="badge rounded-pill <?php echo $securityComplete ? 'bg-success' : 'bg-secondary'; ?> mb-2">
                        Step 4
                    </span>
                </div>
                <div class="mb-3">
                    <?php if ($securityComplete): ?>
                        <i class="fas fa-check-circle text-success fa-3x"></i>
                    <?php else: ?>
                        <i class="far fa-circle text-secondary fa-3x"></i>
                    <?php endif; ?>
                </div>
                <h6 class="fw-bold mb-2">Account Security</h6>
                <p class="small text-muted mb-2">Set strong password and enable security</p>
                <span class="badge <?php echo $securityComplete ? 'bg-success' : 'bg-warning text-dark'; ?> mt-2">
                    <?php echo $securityComplete ? 'Secured' : 'Pending'; ?>
                </span>
            </div>
        </div>
    </div>
</div>

<!-- User Information Card -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 fw-bold text-primary">User Information</h6>
    </div>
    <div class="card-body">
        <?php
        // Check profile lock status from database
        $isFormDisabled = isset($user['profile_locked']) && $user['profile_locked'] == 1;
        $kycUploaded = !empty($user['kyc_document']);
        ?>

        <?php if ($isFormDisabled): ?>
        <div class="alert alert-info border-start border-4 border-info">
            <h6 class="alert-heading"><i class="fas fa-lock me-2"></i>Profile Locked</h6>
            <p class="mb-2">
                Your profile information has been locked
                <?php if ($kycUploaded): ?>
                    because you have uploaded your KYC document.
                <?php else: ?>
                    by the administrator for security purposes.
                <?php endif; ?>
            </p>
            <small class="text-muted">
                <i class="fas fa-info-circle me-1"></i>
                You can still update your profile picture, but other personal information cannot be modified.
            </small>
        </div>
        <?php endif; ?>

        <form method="post" enctype="multipart/form-data" action="<?php echo base_url('users/update_user_profile'); ?>" id="profileForm">

            <div class="row">
                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Full Name
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <input type="text" name="first_name" class="form-control" value="<?php echo $user['first_name']; ?>" <?php echo $isFormDisabled ? 'readonly' : 'required'; ?>>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Last Name
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <input type="text" name="last_name" class="form-control" value="<?php echo $user['last_name']; ?>" <?php echo $isFormDisabled ? 'readonly' : 'required'; ?>>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Username</label>
                        <div class="input-group">
                            <input type="text" name="user_name" class="form-control" id="usernameField" value="<?php echo $user['username']; ?>" readonly>
                            <button class="btn btn-outline-secondary" type="button" onclick="copyUsername()" title="Copy Username">
                                <i class="fas fa-copy"></i>
                            </button>
                        </div>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Phone
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <div class="input-group">
                            <input type="text" name="phone" id="phoneField" class="form-control" value="<?php echo $user['phone']; ?>" maxlength="10" <?php echo $isFormDisabled ? 'readonly' : 'required'; ?>>
                            <button class="btn btn-outline-primary" type="button" id="sendPhoneOtpBtn" <?php echo $isFormDisabled ? 'disabled' : ''; ?>>
                                <?php echo $isFormDisabled ? 'Locked' : 'Send OTP'; ?>
                            </button>
                        </div>
                        <small id="phoneError" class="text-danger"></small>
                        <small id="phoneHelpText" class="text-muted"></small>
                        <input type="hidden" id="phoneVerified" name="phoneVerified" value="0">
                        <input type="hidden" id="originalPhone" value="<?php echo $user['phone']; ?>">
                    </div>

                    <!-- OTP Verification Group -->
                    <div class="mb-3" id="phoneOtpVerificationGroup" style="display: none;">
                        <label class="form-label">Enter OTP sent to your phone</label>
                        <div class="input-group">
                            <input type="text" id="phoneOtpField" class="form-control" placeholder="Enter 6-digit OTP" maxlength="6">
                            <button class="btn btn-success" type="button" id="verifyPhoneOtpBtn">Verify OTP</button>
                        </div>
                        <small id="phoneOtpError" class="text-danger"></small>
                        <small class="text-muted">OTP is valid for 10 minutes</small>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label">Alternative Phone
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <input type="text" name="alternate_phone" class="form-control" value="<?php echo $user['alternate_phone']; ?>" <?php echo $isFormDisabled ? 'readonly' : ''; ?>>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label">Gender
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <select name="gender" class="form-select" <?php echo $isFormDisabled ? 'disabled' : ''; ?>>
                            <option value="">Select Gender</option>
                            <option value="Male" <?php echo ($user['gender'] == 'Male') ? 'selected' : ''; ?>>Male</option>
                            <option value="Female" <?php echo ($user['gender'] == 'Female') ? 'selected' : ''; ?>>Female</option>
                            <option value="Other" <?php echo ($user['gender'] == 'Other') ? 'selected' : ''; ?>>Other</option>
                        </select>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Date of Birth
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <input type="date" name="dob" class="form-control" value="<?php echo isset($user['dob']) ? $user['dob'] : ''; ?>" <?php echo $isFormDisabled ? 'readonly' : 'required'; ?>>
                    </div>
                </div>

                <div class="col-md-6">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Citizenship
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <select name="citizenship" id="citizenship" class="form-select" <?php echo $isFormDisabled ? 'disabled' : 'required'; ?>>
                            <option value="">Select Country</option>
                            <?php
                            // Helper function to convert country code to flag emoji
                            function getFlag($code) {
                                $code = strtoupper($code);
                                if (strlen($code) !== 2) return '🌐';
                                $flag = '';
                                for ($i = 0; $i < 2; $i++) {
                                    $flag .= mb_chr(ord($code[$i]) + 127397, 'UTF-8');
                                }
                                return $flag;
                            }

                            $countries = [
                                'Afghanistan' => 'af', 'Albania' => 'al', 'Algeria' => 'dz', 'Andorra' => 'ad', 'Angola' => 'ao',
                                'Argentina' => 'ar', 'Armenia' => 'am', 'Australia' => 'au', 'Austria' => 'at', 'Azerbaijan' => 'az',
                                'Bahamas' => 'bs', 'Bahrain' => 'bh', 'Bangladesh' => 'bd', 'Barbados' => 'bb', 'Belarus' => 'by',
                                'Belgium' => 'be', 'Belize' => 'bz', 'Benin' => 'bj', 'Bhutan' => 'bt', 'Bolivia' => 'bo',
                                'Bosnia and Herzegovina' => 'ba', 'Botswana' => 'bw', 'Brazil' => 'br', 'Brunei' => 'bn', 'Bulgaria' => 'bg',
                                'Burkina Faso' => 'bf', 'Burundi' => 'bi', 'Cambodia' => 'kh', 'Cameroon' => 'cm', 'Canada' => 'ca',
                                'Cape Verde' => 'cv', 'Central African Republic' => 'cf', 'Chad' => 'td', 'Chile' => 'cl', 'China' => 'cn',
                                'Colombia' => 'co', 'Comoros' => 'km', 'Congo' => 'cg', 'Costa Rica' => 'cr', 'Croatia' => 'hr',
                                'Cuba' => 'cu', 'Cyprus' => 'cy', 'Czech Republic' => 'cz', 'Denmark' => 'dk', 'Djibouti' => 'dj',
                                'Dominica' => 'dm', 'Dominican Republic' => 'do', 'East Timor' => 'tl', 'Ecuador' => 'ec', 'Egypt' => 'eg',
                                'El Salvador' => 'sv', 'Equatorial Guinea' => 'gq', 'Eritrea' => 'er', 'Estonia' => 'ee', 'Ethiopia' => 'et',
                                'Fiji' => 'fj', 'Finland' => 'fi', 'France' => 'fr', 'Gabon' => 'ga', 'Gambia' => 'gm',
                                'Georgia' => 'ge', 'Germany' => 'de', 'Ghana' => 'gh', 'Greece' => 'gr', 'Grenada' => 'gd',
                                'Guatemala' => 'gt', 'Guinea' => 'gn', 'Guinea-Bissau' => 'gw', 'Guyana' => 'gy', 'Haiti' => 'ht',
                                'Honduras' => 'hn', 'Hungary' => 'hu', 'Iceland' => 'is', 'India' => 'in', 'Indonesia' => 'id',
                                'Iran' => 'ir', 'Iraq' => 'iq', 'Ireland' => 'ie', 'Israel' => 'il', 'Italy' => 'it',
                                'Jamaica' => 'jm', 'Japan' => 'jp', 'Jordan' => 'jo', 'Kazakhstan' => 'kz', 'Kenya' => 'ke',
                                'Kiribati' => 'ki', 'North Korea' => 'kp', 'South Korea' => 'kr', 'Kuwait' => 'kw', 'Kyrgyzstan' => 'kg',
                                'Laos' => 'la', 'Latvia' => 'lv', 'Lebanon' => 'lb', 'Lesotho' => 'ls', 'Liberia' => 'lr',
                                'Libya' => 'ly', 'Liechtenstein' => 'li', 'Lithuania' => 'lt', 'Luxembourg' => 'lu', 'Macedonia' => 'mk',
                                'Madagascar' => 'mg', 'Malawi' => 'mw', 'Malaysia' => 'my', 'Maldives' => 'mv', 'Mali' => 'ml',
                                'Malta' => 'mt', 'Marshall Islands' => 'mh', 'Mauritania' => 'mr', 'Mauritius' => 'mu', 'Mexico' => 'mx',
                                'Micronesia' => 'fm', 'Moldova' => 'md', 'Monaco' => 'mc', 'Mongolia' => 'mn', 'Montenegro' => 'me',
                                'Morocco' => 'ma', 'Mozambique' => 'mz', 'Myanmar' => 'mm', 'Namibia' => 'na', 'Nauru' => 'nr',
                                'Nepal' => 'np', 'Netherlands' => 'nl', 'New Zealand' => 'nz', 'Nicaragua' => 'ni', 'Niger' => 'ne',
                                'Nigeria' => 'ng', 'Norway' => 'no', 'Oman' => 'om', 'Pakistan' => 'pk', 'Palau' => 'pw',
                                'Palestine' => 'ps', 'Panama' => 'pa', 'Papua New Guinea' => 'pg', 'Paraguay' => 'py', 'Peru' => 'pe',
                                'Philippines' => 'ph', 'Poland' => 'pl', 'Portugal' => 'pt', 'Qatar' => 'qa', 'Romania' => 'ro',
                                'Russia' => 'ru', 'Rwanda' => 'rw', 'Saint Kitts and Nevis' => 'kn', 'Saint Lucia' => 'lc', 'Saint Vincent and the Grenadines' => 'vc',
                                'Samoa' => 'ws', 'San Marino' => 'sm', 'Sao Tome and Principe' => 'st', 'Saudi Arabia' => 'sa', 'Senegal' => 'sn',
                                'Serbia' => 'rs', 'Seychelles' => 'sc', 'Sierra Leone' => 'sl', 'Singapore' => 'sg', 'Slovakia' => 'sk',
                                'Slovenia' => 'si', 'Solomon Islands' => 'sb', 'Somalia' => 'so', 'South Africa' => 'za', 'South Sudan' => 'ss',
                                'Spain' => 'es', 'Sri Lanka' => 'lk', 'Sudan' => 'sd', 'Suriname' => 'sr', 'Swaziland' => 'sz',
                                'Sweden' => 'se', 'Switzerland' => 'ch', 'Syria' => 'sy', 'Taiwan' => 'tw', 'Tajikistan' => 'tj',
                                'Tanzania' => 'tz', 'Thailand' => 'th', 'Togo' => 'tg', 'Tonga' => 'to', 'Trinidad and Tobago' => 'tt',
                                'Tunisia' => 'tn', 'Turkey' => 'tr', 'Turkmenistan' => 'tm', 'Tuvalu' => 'tv', 'Uganda' => 'ug',
                                'Ukraine' => 'ua', 'United Arab Emirates' => 'ae', 'United Kingdom' => 'gb', 'United States' => 'us', 'Uruguay' => 'uy',
                                'Uzbekistan' => 'uz', 'Vanuatu' => 'vu', 'Vatican City' => 'va', 'Venezuela' => 've', 'Vietnam' => 'vn',
                                'Yemen' => 'ye', 'Zambia' => 'zm', 'Zimbabwe' => 'zw'
                            ];

                            $selectedCountry = isset($user['citizenship']) ? $user['citizenship'] : '';

                            foreach ($countries as $country => $code) {
                                $selected = ($selectedCountry === $country) ? 'selected' : '';
                                $flag = getFlag($code);
                                echo "<option value=\"$country\" $selected>$flag $country</option>";
                            }
                            ?>
                        </select>
                    </div>
                </div>

                <div class="col-12">
                    <div class="mb-3">
                        <label class="form-label"><span class="text-danger">*</span> Address
                            <?php if ($isFormDisabled): ?><i class="fas fa-lock text-muted ms-1" title="Locked due to KYC upload"></i><?php endif; ?>
                        </label>
                        <textarea name="address" class="form-control" rows="3" <?php echo $isFormDisabled ? 'readonly' : 'required'; ?>><?php echo $user['address']; ?></textarea>
                    </div>
                </div>

                <div class="col-12">
                    <div class="mb-3">
                        <label class="form-label">
                            <span class="text-danger">*</span> KYC Document
                            <?php if ($isFormDisabled): ?><i class="fas fa-check-circle text-success ms-1" title="KYC Document Already Uploaded"></i><?php endif; ?>
                            <small class="text-danger d-block">(Upload Aadhaar Card, Voter ID, Driving License, or other valid Indian government-issued ID)</small>
                            <small class="text-danger d-block">Max 10 MB</small>
                        </label>
                        <?php if (!empty($user['kyc_document'])): ?>
                            <div class="alert alert-success border-start border-4 border-success">
                                <i class="fas fa-check-circle me-2"></i><strong>KYC Document Uploaded and Verified</strong><br>
                                <div class="mt-2">
                                    <a href="<?php echo base_url('uploads/kyc_documents/' . $user['kyc_document']); ?>" target="_blank" class="btn btn-sm btn-outline-success">
                                        <i class="fas fa-eye me-1"></i>View Document
                                    </a>
                                </div>
                            </div>
                            <small class="text-muted">
                                <i class="fas fa-shield-alt me-1"></i>Your KYC document has been verified and cannot be deleted for compliance purposes.
                            </small>
                        <?php else: ?>
                            <input type="file" name="kyc_document" class="form-control" accept=".jpg,.jpeg,.png,.pdf">
                            <small class="text-warning">
                                <i class="fas fa-exclamation-triangle me-1"></i>Once you upload your KYC document, you will not be able to edit your personal information.
                            </small>
                        <?php endif; ?>
                    </div>
                </div>

                <div class="col-12">
                    <?php if ($isFormDisabled): ?>
                        <div class="alert alert-warning">
                            <i class="fas fa-lock me-2"></i><strong>Profile Update Disabled</strong>
                            <p class="mb-0">Your profile information is locked because you have uploaded your KYC document. Only profile picture can be updated.</p>
                        </div>
                    <?php endif; ?>

                    <div class="d-flex justify-content-between align-items-center">
                        <button type="submit" class="btn <?php echo $isFormDisabled ? 'btn-secondary' : 'btn-success'; ?>" id="updateProfileBtn" <?php echo $isFormDisabled ? 'disabled' : ''; ?>>
                            <i class="fas <?php echo $isFormDisabled ? 'fa-lock' : 'fa-save'; ?> me-1"></i>
                            <?php echo $isFormDisabled ? 'Profile Locked' : 'Update Profile'; ?>
                        </button>

                        <a href="javascript:void(0);" class="btn btn-danger" id="deleteBtn">
                            <i class="fas fa-trash me-1"></i>Delete Account
                        </a>
                    </div>
                </div>
            </div>
        </form>
    </div>
</div>

<!-- Password Change Section -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 fw-bold text-primary">Change Password</h6>
    </div>
    <div class="card-body">
        <?php if ($kycUploaded): ?>
        <div class="alert alert-success mb-3">
            <i class="fas fa-info-circle me-2"></i><strong>Password changes are always allowed</strong> - Even though your profile is locked, you can still change your password.
        </div>
        <?php endif; ?>

        <form method="post" action="<?php echo base_url('users/change_password'); ?>" id="passwordChangeForm">
            <div class="row">
                <div class="col-md-6">
                    <div class="mb-3">
                        <label for="current_password" class="form-label"><span class="text-danger">*</span> Current Password</label>
                        <div class="input-group">
                            <input type="password" name="current_password" id="current_password" class="form-control" placeholder="Enter current password" required>
                            <button class="btn btn-outline-secondary" type="button" onclick="togglePassword('current_password')">
                                <i class="fas fa-eye" id="current_password_icon"></i>
                            </button>
                        </div>
                    </div>

                    <div class="mb-3">
                        <label for="new_password" class="form-label"><span class="text-danger">*</span> New Password</label>
                        <div class="input-group">
                            <input type="password" name="new_password" id="new_password" class="form-control" placeholder="Enter new password" required>
                            <button class="btn btn-outline-secondary" type="button" onclick="togglePassword('new_password')">
                                <i class="fas fa-eye" id="new_password_icon"></i>
                            </button>
                        </div>
                        <small class="text-muted">Password must be at least 8 characters long and contain at least one letter and one number.</small>
                    </div>

                    <div class="mb-3">
                        <label for="confirm_password" class="form-label"><span class="text-danger">*</span> Confirm New Password</label>
                        <div class="input-group">
                            <input type="password" name="confirm_password" id="confirm_password" class="form-control" placeholder="Confirm new password" required>
                            <button class="btn btn-outline-secondary" type="button" onclick="togglePassword('confirm_password')">
                                <i class="fas fa-eye" id="confirm_password_icon"></i>
                            </button>
                        </div>
                    </div>

                    <button type="submit" class="btn btn-primary" id="changePasswordBtn">
                        <i class="fas fa-key me-1"></i>Change Password
                    </button>
                </div>

                <div class="col-md-6">
                    <div class="alert alert-info">
                        <h6 class="alert-heading"><i class="fas fa-shield-alt me-2"></i>Password Security Tips</h6>
                        <ul class="mb-0">
                            <li>Use at least 8 characters</li>
                            <li>Include both letters and numbers</li>
                            <li>Avoid using personal information</li>
                            <li>Don't reuse old passwords</li>
                            <li>Consider using special characters for extra security</li>
                        </ul>
                    </div>
                </div>
            </div>
        </form>
    </div>
</div>

<!-- Secure Account Deletion Modal -->
<div class="modal fade" id="secureDeleteModal" tabindex="-1" aria-labelledby="secureDeleteModalLabel" aria-hidden="true">
    <div class="modal-dialog modal-lg">
        <div class="modal-content">
            <div class="modal-header bg-danger text-white">
                <h5 class="modal-title" id="secureDeleteModalLabel">
                    <i class="fas fa-exclamation-triangle me-2"></i>Permanently Delete Account
                </h5>
                <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close"></button>
            </div>
            <div class="modal-body">
                <!-- Step 1: Warning and Confirmation -->
                <div id="deleteStep1" class="delete-step">
                    <div class="alert alert-danger">
                        <h6 class="alert-heading"><i class="fas fa-skull-crossbones me-2"></i>DANGER ZONE - PERMANENT ACTION</h6>
                        <p class="mb-2">This action will <strong>permanently delete</strong> your account and cannot be undone.</p>
                        <hr>
                        <p class="mb-0"><small>All your data, projects, files, and account history will be lost forever.</small></p>
                    </div>

                    <div class="card border-warning mb-3">
                        <div class="card-header bg-warning text-dark"><strong>What will be deleted:</strong></div>
                        <div class="card-body">
                            <ul class="mb-0">
                                <li>Personal profile information</li>
                                <li>Profile picture and KYC documents</li>
                                <li>All project data and history</li>
                                <li>Payment records and transaction history</li>
                                <li>Account preferences and settings</li>
                            </ul>
                        </div>
                    </div>

                    <div class="mb-3">
                        <label for="deleteConfirmation" class="form-label fw-bold">
                            Type <span class="text-danger">"DELETE"</span> to confirm:
                        </label>
                        <input type="text" class="form-control" id="deleteConfirmation" placeholder="Type DELETE here" maxlength="6">
                        <small class="text-muted">This field is case-sensitive</small>
                    </div>

                    <div class="mb-3">
                        <label for="captchaInput" class="form-label fw-bold">Solve the Math Problem:</label>
                        <div class="row">
                            <div class="col-md-6">
                                <div id="captchaDisplay" class="border rounded p-3 text-center bg-light" style="font-size: 24px; font-weight: bold; min-height: 60px; display: flex; align-items: center; justify-content: center; cursor: pointer;" title="Click to refresh">
                                    <span id="captchaQuestion">Loading...</span>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <input type="text" class="form-control" id="captchaInput" placeholder="Enter answer" maxlength="3">
                                <small class="text-muted">Click question to refresh</small>
                                <input type="hidden" id="captchaAnswer" value="">
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Step 2: OTP Verification -->
                <div id="deleteStep2" class="delete-step" style="display: none;">
                    <div class="alert alert-info">
                        <h6 class="alert-heading"><i class="fas fa-shield-alt me-2"></i>Email Verification Required</h6>
                        <p class="mb-0">We've sent a verification code to your email address. Please enter it below to complete the account deletion.</p>
                    </div>

                    <div class="mb-3">
                        <label for="otpInput" class="form-label fw-bold">Enter 6-digit OTP:</label>
                        <input type="text" class="form-control text-center" id="otpInput" placeholder="000000" maxlength="6" style="font-size: 24px; letter-spacing: 5px;">
                        <small class="text-muted">Check your email for the verification code</small>
                    </div>

                    <div class="text-center">
                        <button type="button" class="btn btn-link" id="resendOtpBtn">
                            <i class="fas fa-redo me-1"></i>Resend OTP
                        </button>
                    </div>
                </div>
            </div>
            <div class="modal-footer">
                <button type="button" class="btn btn-secondary" data-bs-dismiss="modal">
                    <i class="fas fa-times me-1"></i>Cancel
                </button>
                <button type="button" class="btn btn-danger" id="proceedDeleteBtn">
                    <i class="fas fa-paper-plane me-1"></i>Send Verification Email
                </button>
                <button type="button" class="btn btn-danger" id="finalDeleteBtn" style="display: none;">
                    <i class="fas fa-trash me-1"></i>Delete Account Forever
                </button>
            </div>
        </div>
    </div>
</div>

<!-- Load Phone OTP Handler -->
<script src="<?php echo base_url('assets/js/phone-otp-handler.js'); ?>"></script>


<?php start_js(); ?>
<script>
const base_url = '<?php echo base_url(); ?>';

// Copy username function
function copyUsername() {
    var usernameField = document.getElementById('usernameField');
    usernameField.select();
    document.execCommand('copy');
    showSuccess('Copied!', 'Username copied to clipboard.');
}

// Toggle password visibility
function togglePassword(fieldId) {
    const field = document.getElementById(fieldId);
    const icon = document.getElementById(fieldId + '_icon');

    if (field.type === 'password') {
        field.type = 'text';
        icon.classList.remove('fa-eye');
        icon.classList.add('fa-eye-slash');
    } else {
        field.type = 'password';
        icon.classList.remove('fa-eye-slash');
        icon.classList.add('fa-eye');
    }
}

$(document).ready(function() {
    // Initialize Phone OTP Handler
    PhoneOTPHandler.init({
        elements: {
            phoneField: '#phoneField',
            phoneError: '#phoneError',
            sendOtpBtn: '#sendPhoneOtpBtn',
            otpField: '#phoneOtpField',
            otpError: '#phoneOtpError',
            verifyOtpBtn: '#verifyPhoneOtpBtn',
            otpGroup: '#phoneOtpVerificationGroup',
            phoneVerifiedField: '#phoneVerified',
            originalPhoneField: '#originalPhone'
        },
        sendOtpUrl: base_url + 'users/send_phone_otp_settings',
        verifyOtpUrl: base_url + 'users/verify_phone_otp_settings'
    });

    // Password form submission - validation handled by PHP controller
    $('#passwordChangeForm').on('submit', function() {
        $('#changePasswordBtn').prop('disabled', true).html('<i class="fas fa-spinner fa-spin me-1"></i>Changing Password...');
    });

    // Secure Delete Account Modal
    let currentCaptchaAnswer = 0;

    $('#deleteBtn').click(function() {
        const modal = new bootstrap.Modal(document.getElementById('secureDeleteModal'));
        modal.show();
        generateCaptcha();
    });

    $('#captchaDisplay').click(function() {
        generateCaptcha();
    });

    function generateCaptcha() {
        const num1 = Math.floor(Math.random() * 20) + 1;
        const num2 = Math.floor(Math.random() * 20) + 1;
        const operations = ['+', '-', '*'];
        const operation = operations[Math.floor(Math.random() * operations.length)];

        let question, answer;

        switch(operation) {
            case '+':
                question = `${num1} + ${num2} = ?`;
                answer = num1 + num2;
                break;
            case '-':
                const larger = Math.max(num1, num2);
                const smaller = Math.min(num1, num2);
                question = `${larger} - ${smaller} = ?`;
                answer = larger - smaller;
                break;
            case '*':
                const smallNum1 = Math.floor(Math.random() * 10) + 1;
                const smallNum2 = Math.floor(Math.random() * 10) + 1;
                question = `${smallNum1} × ${smallNum2} = ?`;
                answer = smallNum1 * smallNum2;
                break;
        }

        $('#captchaQuestion').text(question);
        $('#captchaAnswer').val(answer);
        currentCaptchaAnswer = answer;
        $('#captchaInput').val('');
    }

    $('#deleteConfirmation, #captchaInput').on('input', function() {
        const deleteConfirmation = $('#deleteConfirmation').val();
        const captchaInput = $('#captchaInput').val();

        if (deleteConfirmation.toUpperCase() === 'DELETE' && captchaInput.length >= 1) {
            $('#proceedDeleteBtn').prop('disabled', false);
        } else {
            $('#proceedDeleteBtn').prop('disabled', true);
        }
    });

    $('#proceedDeleteBtn').click(function() {
        const deleteConfirmation = $('#deleteConfirmation').val();
        const captchaInput = $('#captchaInput').val();
        const captchaAnswer = $('#captchaAnswer').val();

        if (deleteConfirmation.toUpperCase() !== 'DELETE') {
            showError('Confirmation Required', 'Please type "DELETE" exactly as shown.');
            return;
        }

        if (parseInt(captchaInput) !== parseInt(captchaAnswer)) {
            showError('Incorrect Answer', 'The math problem answer is incorrect. Please try again.');
            generateCaptcha();
            return;
        }

        $(this).prop('disabled', true).html('<i class="fas fa-spinner fa-spin me-1"></i>Sending...');

        $.ajax({
            url: base_url + 'users/send_delete_account_otp',
            type: 'POST',
            data: { delete_confirmation: deleteConfirmation, captcha: captchaInput, captcha_answer: captchaAnswer },
            dataType: 'json',
            success: function(response) {
                if (response.success) {
                    $('#deleteStep1').hide();
                    $('#deleteStep2').show();
                    $('#proceedDeleteBtn').hide();
                    $('#finalDeleteBtn').show();
                    showSuccess('OTP Sent!', response.message);
                } else {
                    showError('Error', response.message);
                    generateCaptcha();
                }
            },
            complete: function() {
                $('#proceedDeleteBtn').prop('disabled', false).html('<i class="fas fa-paper-plane me-1"></i>Send Verification Email');
            }
        });
    });

    $('#otpInput').on('input', function() {
        const otp = $(this).val().replace(/\D/g, '');
        $(this).val(otp);
        $('#finalDeleteBtn').prop('disabled', otp.length !== 6);
    });

    $('#finalDeleteBtn').click(function() {
        const otp = $('#otpInput').val();

        if (otp.length !== 6) {
            showError('Invalid OTP', 'Please enter the complete 6-digit OTP.');
            return;
        }

        showConfirm('Final Confirmation', 'This will permanently delete your account. This action cannot be undone!', function(result) {
            if (result.isConfirmed) {
                $('#finalDeleteBtn').prop('disabled', true).html('<i class="fas fa-spinner fa-spin me-1"></i>Deleting...');

                $.ajax({
                    url: base_url + 'users/verify_delete_account_otp',
                    type: 'POST',
                    data: { otp: otp },
                    dataType: 'json',
                    success: function(response) {
                        if (response.success) {
                            showSuccess('Account Deleted', response.message).then(() => {
                                window.location.href = response.redirect;
                            });
                        } else {
                            showError('Verification Failed', response.message);
                        }
                    },
                    complete: function() {
                        $('#finalDeleteBtn').prop('disabled', false).html('<i class="fas fa-trash me-1"></i>Delete Account Forever');
                    }
                });
            }
        });
    });

    $('#resendOtpBtn').click(function() {
        $('#deleteStep2').hide();
        $('#deleteStep1').show();
        $('#finalDeleteBtn').hide();
        $('#proceedDeleteBtn').show();
        $('#deleteConfirmation').val('');
        $('#captchaInput').val('');
        $('#otpInput').val('');
        generateCaptcha();
    });

    // Countries loaded from PHP - no JavaScript needed!
});

// Flash messages
<?php if ($this->session->flashdata('success')): ?>
    showSuccess('Success!', '<?php echo $this->session->flashdata('success'); ?>');
<?php endif; ?>

<?php if ($this->session->flashdata('error')): ?>
    showError('Oops!', '<?php echo $this->session->flashdata('error'); ?>');
<?php endif; ?>
</script>
<?php end_js(); ?>
