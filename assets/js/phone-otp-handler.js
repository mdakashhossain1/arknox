/**
 * Phone OTP Handler - Centralized Phone Verification Module
 * Handles phone number validation, OTP sending, and verification
 */

const PhoneOTPHandler = {
    config: {
        phoneLength: 10,
        otpLength: 6,
        sendOtpUrl: null,
        verifyOtpUrl: null
    },

    elements: {
        phoneField: null,
        phoneError: null,
        sendOtpBtn: null,
        otpField: null,
        otpError: null,
        verifyOtpBtn: null,
        otpGroup: null,
        phoneVerifiedField: null,
        originalPhoneField: null
    },

    /**
     * Initialize the phone OTP handler
     * @param {Object} options - Configuration options
     */
    init: function(options) {
        // Merge configurations
        this.config = { ...this.config, ...options.config };
        this.elements = { ...this.elements, ...options.elements };

        // Validate required elements
        if (!this.elements.phoneField) {
            console.error('Phone field is required');
            return;
        }

        // Set URLs
        var _base = (typeof base_url !== 'undefined') ? base_url : '';
        this.config.sendOtpUrl = options.sendOtpUrl || _base + 'users/send_phone_otp_settings';
        this.config.verifyOtpUrl = options.verifyOtpUrl || _base + 'users/verify_phone_otp_settings';

        // Initialize
        this.bindEvents();
        this.initializePhoneState();
    },

    /**
     * Bind all events
     */
    bindEvents: function() {
        const self = this;

        // Phone field input validation
        $(this.elements.phoneField).on('input', function() {
            self.handlePhoneInput();
        });

        // Send OTP button
        if (this.elements.sendOtpBtn) {
            $(this.elements.sendOtpBtn).on('click', function() {
                self.sendOTP();
            });
        }

        // Verify OTP button
        if (this.elements.verifyOtpBtn) {
            $(this.elements.verifyOtpBtn).on('click', function() {
                self.verifyOTP();
            });
        }

        // OTP field input (only numbers)
        if (this.elements.otpField) {
            $(this.elements.otpField).on('input', function() {
                const otp = $(this).val().replace(/\D/g, '');
                $(this).val(otp);
            });
        }
    },

    /**
     * Initialize phone field state
     */
    initializePhoneState: function() {
        const originalPhone = $(this.elements.originalPhoneField).val();

        if (originalPhone && originalPhone.length === this.config.phoneLength) {
            $(this.elements.phoneField).addClass('is-valid').prop('readonly', true);
            $(this.elements.phoneVerifiedField).val('1');

            if (this.elements.sendOtpBtn) {
                $(this.elements.sendOtpBtn)
                    .prop('disabled', true)
                    .addClass('btn-success')
                    .removeClass('btn-outline-primary')
                    .text('Verified');
            }
        }
    },

    /**
     * Handle phone input changes
     */
    handlePhoneInput: function() {
        const currentPhone = $(this.elements.phoneField).val().replace(/\D/g, '');
        const originalPhone = $(this.elements.originalPhoneField).val();

        // Update field with numbers only
        $(this.elements.phoneField).val(currentPhone);

        // Clear error
        if (this.elements.phoneError) {
            $(this.elements.phoneError).text('');
        }

        // Check phone length validity
        const isValidLength = currentPhone.length === this.config.phoneLength;
        const isIncomplete = currentPhone.length > 0 && currentPhone.length < this.config.phoneLength;
        const matchesOriginal = currentPhone === originalPhone;

        // Phone matches original and is valid
        if (matchesOriginal && originalPhone && originalPhone.length === this.config.phoneLength) {
            $(this.elements.phoneVerifiedField).val('1');
            $(this.elements.phoneField).addClass('is-valid').removeClass('is-invalid').prop('readonly', true);

            if (this.elements.sendOtpBtn) {
                $(this.elements.sendOtpBtn)
                    .prop('disabled', true)
                    .removeClass('btn-outline-primary')
                    .addClass('btn-success')
                    .text('Verified');
            }
        }
        // Phone changed from original
        else if (!matchesOriginal) {
            $(this.elements.phoneVerifiedField).val('0');

            if (this.elements.otpGroup) {
                $(this.elements.otpGroup).hide();
            }

            if (this.elements.sendOtpBtn) {
                $(this.elements.sendOtpBtn)
                    .removeClass('btn-success')
                    .addClass('btn-outline-primary')
                    .text('Send OTP');
            }

            // Valid 10-digit number (different from original) - neutral state, ready to verify
            if (isValidLength) {
                $(this.elements.phoneField).removeClass('is-valid is-invalid'); // Neutral - no red or green
                if (this.elements.sendOtpBtn) {
                    $(this.elements.sendOtpBtn).prop('disabled', false);
                }
            }
            // Incomplete number - show red error
            else if (isIncomplete) {
                $(this.elements.phoneField).removeClass('is-valid').addClass('is-invalid');
                if (this.elements.sendOtpBtn) {
                    $(this.elements.sendOtpBtn).prop('disabled', true);
                }
                if (this.elements.phoneError) {
                    $(this.elements.phoneError).text(`Please enter a valid ${this.config.phoneLength}-digit mobile number.`);
                }
            }
            // Empty - neutral
            else {
                $(this.elements.phoneField).removeClass('is-valid is-invalid');
                if (this.elements.sendOtpBtn) {
                    $(this.elements.sendOtpBtn).prop('disabled', true);
                }
            }
        }
    },

    /**
     * Send OTP to phone
     */
    sendOTP: function() {
        const phone = $(this.elements.phoneField).val();

        // Validate phone length
        if (phone.length !== this.config.phoneLength) {
            if (this.elements.phoneError) {
                $(this.elements.phoneError).text(`Please enter a valid ${this.config.phoneLength}-digit mobile number.`);
            }
            return;
        }

        // Clear errors
        if (this.elements.phoneError) {
            $(this.elements.phoneError).text('');
        }

        // Update button state
        $(this.elements.sendOtpBtn).prop('disabled', true).text('Sending...');

        // Send AJAX request
        $.ajax({
            url: this.config.sendOtpUrl,
            type: 'POST',
            data: { phone: phone },
            dataType: 'json',
            success: (response) => {
                if (response.success) {
                    // Show OTP input group
                    if (this.elements.otpGroup) {
                        $(this.elements.otpGroup).show();
                    }

                    // Update button
                    $(this.elements.sendOtpBtn)
                        .text('OTP Sent')
                        .addClass('btn-success');

                    // Show success message
                    if (typeof showSuccess === 'function') {
                        showSuccess('OTP Sent!', response.message);
                    }
                } else {
                    // Show error
                    if (this.elements.phoneError) {
                        $(this.elements.phoneError).text(response.error || 'Failed to send OTP');
                    }

                    // Reset button
                    $(this.elements.sendOtpBtn).prop('disabled', false).text('Send OTP');
                }
            },
            error: () => {
                // Network error
                if (this.elements.phoneError) {
                    $(this.elements.phoneError).text('Network error. Please try again.');
                }

                // Reset button
                $(this.elements.sendOtpBtn).prop('disabled', false).text('Send OTP');
            }
        });
    },

    /**
     * Verify OTP
     */
    verifyOTP: function() {
        const phone = $(this.elements.phoneField).val();
        const otp = $(this.elements.otpField).val();

        // Validate OTP length
        if (otp.length !== this.config.otpLength) {
            if (this.elements.otpError) {
                $(this.elements.otpError).text(`Please enter a valid ${this.config.otpLength}-digit OTP.`);
            }
            return;
        }

        // Clear errors
        if (this.elements.otpError) {
            $(this.elements.otpError).text('');
        }

        // Update button state
        $(this.elements.verifyOtpBtn).prop('disabled', true).text('Verifying...');

        // Send AJAX request
        $.ajax({
            url: this.config.verifyOtpUrl,
            type: 'POST',
            data: { phone: phone, otp: otp },
            dataType: 'json',
            success: (response) => {
                if (response.success) {
                    // Mark as verified
                    $(this.elements.phoneVerifiedField).val('1');
                    $(this.elements.phoneField).addClass('is-valid').prop('readonly', true);

                    // Hide OTP group
                    if (this.elements.otpGroup) {
                        $(this.elements.otpGroup).hide();
                    }

                    // Update send button
                    if (this.elements.sendOtpBtn) {
                        $(this.elements.sendOtpBtn)
                            .prop('disabled', true)
                            .text('Verified')
                            .addClass('btn-success');
                    }

                    // Show success message
                    if (typeof showSuccess === 'function') {
                        showSuccess('Verified!', response.message);
                    }
                } else {
                    // Show error
                    if (this.elements.otpError) {
                        $(this.elements.otpError).text(response.error || 'Invalid OTP');
                    }

                    // Reset button
                    $(this.elements.verifyOtpBtn).prop('disabled', false).text('Verify OTP');
                }
            },
            error: () => {
                // Network error
                if (this.elements.otpError) {
                    $(this.elements.otpError).text('Network error. Please try again.');
                }

                // Reset button
                $(this.elements.verifyOtpBtn).prop('disabled', false).text('Verify OTP');
            }
        });
    }
};

// Make it available globally
window.PhoneOTPHandler = PhoneOTPHandler;
