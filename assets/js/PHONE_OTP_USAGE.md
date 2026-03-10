# Phone OTP Handler - Usage Guide

A centralized, reusable JavaScript module for handling phone number validation and OTP verification.

## Features

✅ Phone number validation (10-digit default, configurable)
✅ OTP sending via AJAX
✅ OTP verification via AJAX
✅ Visual feedback (Bootstrap validation classes)
✅ Auto-state management (verified/unverified)
✅ Error handling
✅ Success notifications
✅ Completely reusable across all pages

## Installation

### 1. Include the script in your view:

```php
<script src="<?php echo base_url('assets/js/phone-otp-handler.js'); ?>"></script>
```

### 2. Add required HTML elements:

```html
<!-- Phone Input -->
<input type="text" id="phoneField" name="phone" class="form-control" maxlength="10">
<small id="phoneError" class="text-danger"></small>
<input type="hidden" id="phoneVerified" name="phoneVerified" value="0">
<input type="hidden" id="originalPhone" value="<?php echo $user['phone']; ?>">

<!-- Send OTP Button -->
<button type="button" id="sendPhoneOtpBtn" class="btn btn-outline-primary">Send OTP</button>

<!-- OTP Verification Group (hidden by default) -->
<div id="phoneOtpVerificationGroup" style="display: none;">
    <input type="text" id="phoneOtpField" class="form-control" placeholder="Enter 6-digit OTP" maxlength="6">
    <small id="phoneOtpError" class="text-danger"></small>
    <button type="button" id="verifyPhoneOtpBtn" class="btn btn-success">Verify OTP</button>
</div>
```

### 3. Initialize in your JavaScript:

```javascript
$(document).ready(function() {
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
        sendOtpUrl: base_url + 'users/send_phone_otp',
        verifyOtpUrl: base_url + 'users/verify_phone_otp'
    });
});
```

## Configuration Options

### Elements (all optional except phoneField)

| Element | Required | Description |
|---------|----------|-------------|
| `phoneField` | ✅ Yes | Main phone input field |
| `phoneError` | No | Error message display element |
| `sendOtpBtn` | No | Button to send OTP |
| `otpField` | No | OTP input field |
| `otpError` | No | OTP error message display |
| `verifyOtpBtn` | No | Button to verify OTP |
| `otpGroup` | No | Container to show/hide OTP input |
| `phoneVerifiedField` | No | Hidden field to store verification status |
| `originalPhoneField` | No | Hidden field with original phone number |

### URLs

| Option | Default | Description |
|--------|---------|-------------|
| `sendOtpUrl` | `users/send_phone_otp_settings` | API endpoint to send OTP |
| `verifyOtpUrl` | `users/verify_phone_otp_settings` | API endpoint to verify OTP |

### Config

| Option | Default | Description |
|--------|---------|-------------|
| `phoneLength` | 10 | Expected phone number length |
| `otpLength` | 6 | Expected OTP length |

## Advanced Example

### Custom phone length (e.g., 11 digits):

```javascript
PhoneOTPHandler.init({
    config: {
        phoneLength: 11,
        otpLength: 6
    },
    elements: {
        phoneField: '#phoneField',
        // ... other elements
    },
    sendOtpUrl: base_url + 'api/send_otp',
    verifyOtpUrl: base_url + 'api/verify_otp'
});
```

## Minimal Example (Phone validation only)

If you only need phone validation without OTP:

```javascript
PhoneOTPHandler.init({
    elements: {
        phoneField: '#phoneField',
        phoneError: '#phoneError',
        phoneVerifiedField: '#phoneVerified',
        originalPhoneField: '#originalPhone'
    }
});
```

## How It Works

### 1. Phone Input Validation
- Automatically removes non-numeric characters
- Validates length (default 10 digits)
- Shows error messages for invalid input
- Compares with original phone number
- Marks as verified if matches original

### 2. OTP Sending
- Validates phone number before sending
- Makes AJAX call to `sendOtpUrl`
- Updates button state (disabled while sending)
- Shows OTP input group on success
- Displays error messages on failure

### 3. OTP Verification
- Validates OTP length before verifying
- Makes AJAX call to `verifyOtpUrl`
- Marks phone as verified on success
- Locks phone field (readonly) after verification
- Updates hidden field `phoneVerified` to '1'

## Controller Response Format

### Send OTP Response:

```php
// Success
echo json_encode([
    'success' => true,
    'message' => 'OTP sent successfully to your phone'
]);

// Error
echo json_encode([
    'success' => false,
    'error' => 'Failed to send OTP. Please try again.'
]);
```

### Verify OTP Response:

```php
// Success
echo json_encode([
    'success' => true,
    'message' => 'Phone number verified successfully'
]);

// Error
echo json_encode([
    'success' => false,
    'error' => 'Invalid OTP. Please try again.'
]);
```

## Integration with Forms

The module automatically updates the hidden field `phoneVerified` with:
- `'0'` - Not verified / phone changed
- `'1'` - Verified

Check this in your controller:

```php
$phoneVerified = $this->input->post('phoneVerified');

if ($phoneVerified !== '1') {
    $this->session->set_flashdata('error', 'Phone number must be verified');
    redirect('users/settings');
    return;
}
```

## Benefits

### Before (Duplicate Code in Every Page):
- 93 lines of JavaScript per page
- Difficult to maintain
- Inconsistent behavior
- Hard to update

### After (Centralized Module):
- 14 lines of configuration per page
- Single source of truth
- Consistent behavior everywhere
- Easy updates - change once, applies everywhere

## Example Pages Using This Module

1. `application/views/users/general_setting.php` - User settings page
2. Add to any registration/profile page that needs phone verification

## Troubleshooting

### OTP button not working
- Check that `sendOtpBtn` element exists
- Verify `sendOtpUrl` is correct
- Check browser console for errors

### Phone not getting marked as verified
- Ensure `phoneVerifiedField` exists
- Check that controller returns correct JSON response
- Verify `verifyOtpUrl` is correct

### Visual feedback not showing
- Make sure Bootstrap CSS is loaded
- Check that error elements (`phoneError`, `otpError`) exist
