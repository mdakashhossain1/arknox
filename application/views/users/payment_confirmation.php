<?php start_css(); ?>
<style>
.payment-mode-card {
    border: none;
    border-radius: 15px;
    box-shadow: 0 5px 15px rgba(0,0,0,0.1);
    max-width: 500px;
    margin: 50px auto;
}

.payment-mode-option {
    border: 2px solid #e9ecef;
    border-radius: 10px;
    padding: 20px;
    margin-bottom: 15px;
    cursor: pointer;
    transition: all 0.3s ease;
}

.payment-mode-option:hover {
    border-color: #F25C05;
    background-color: #fff5f0;
}

.payment-mode-option.selected {
    border-color: #F25C05;
    background-color: #fff5f0;
}

.payment-mode-icon {
    width: 50px;
    height: 50px;
    background: linear-gradient(135deg, #F25C05 0%, #d14d04 100%);
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: white;
    font-size: 1.5rem;
}

.btn-primary {
    background-color: #F25C05;
    border-color: #F25C05;
    border-radius: 25px;
    padding: 12px 40px;
}

.btn-primary:hover {
    background-color: #d14d04;
    border-color: #d14d04;
}
</style>
<?php end_css(); ?>

<!-- Page Header -->
<div class="text-center mb-4">
    <h1 class="h3 mb-2 text-gray-800">Select Payment Mode</h1>
    <p class="text-muted">Choose how you would like to make your payment</p>
</div>

<!-- Payment Mode Selection Card -->
<div class="card payment-mode-card">
    <div class="card-body p-4">
        <form id="paymentModeForm">
            <div class="mb-4">
                <label class="form-label fw-bold">Payment Mode</label>

                <!-- Online Payment Option -->
                <div class="payment-mode-option" data-value="online">
                    <div class="d-flex align-items-center">
                        <div class="payment-mode-icon me-3">
                            <i class="fas fa-credit-card"></i>
                        </div>
                        <div class="flex-grow-1">
                            <h5 class="mb-1">Online Payment</h5>
                            <p class="mb-0 text-muted small">Pay securely using Credit/Debit Card, UPI, Net Banking</p>
                        </div>
                        <div>
                            <i class="fas fa-check-circle text-success" style="display: none;"></i>
                        </div>
                    </div>
                </div>

                <!-- Offline Payment Option -->
                <div class="payment-mode-option" data-value="offline">
                    <div class="d-flex align-items-center">
                        <div class="payment-mode-icon me-3">
                            <i class="fas fa-file-invoice"></i>
                        </div>
                        <div class="flex-grow-1">
                            <h5 class="mb-1">Offline Payment</h5>
                            <p class="mb-0 text-muted small">Pay via Bank Transfer, Cheque, or Cash Deposit</p>
                        </div>
                        <div>
                            <i class="fas fa-check-circle text-success" style="display: none;"></i>
                        </div>
                    </div>
                </div>
            </div>

            <input type="hidden" id="payment_mode" name="payment_mode" value="" required>

            <div class="d-grid">
                <button type="submit" class="btn btn-primary btn-lg">
                    <i class="fas fa-arrow-right me-2"></i> Continue to Payment
                </button>
            </div>
        </form>
    </div>
</div>

<!-- Payment Info -->
<div class="row mt-4">
    <div class="col-md-6 mx-auto">
        <div class="card">
            <div class="card-body">
                <h6 class="card-title">
                    <i class="fas fa-shield-alt text-success"></i> Secure Payment
                </h6>
                <p class="small text-muted mb-0">
                    All transactions are encrypted and secure. Your payment information is never stored on our servers.
                </p>
            </div>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
$(document).ready(function() {
    // Handle payment mode selection
    $('.payment-mode-option').on('click', function() {
        // Remove selected class from all options
        $('.payment-mode-option').removeClass('selected');
        $('.payment-mode-option i.fa-check-circle').hide();

        // Add selected class to clicked option
        $(this).addClass('selected');
        $(this).find('i.fa-check-circle').show();

        // Set the hidden input value
        const value = $(this).data('value');
        $('#payment_mode').val(value);
    });

    // Handle form submission
    $('#paymentModeForm').on('submit', function(e) {
        e.preventDefault();

        const paymentMode = $('#payment_mode').val();

        if (!paymentMode) {
            showError('Selection Required', 'Please select a payment mode to continue.');
            return;
        }

        if (paymentMode === 'online') {
            window.location.href = base_url + 'payment/online_payment';
        } else if (paymentMode === 'offline') {
            window.location.href = base_url + 'payment/manual_payment';
        } else {
            showError('Invalid Selection', 'Please select a valid payment mode.');
        }
    });
});
</script>
<?php end_js(); ?>
