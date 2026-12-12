<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Online Payment</title>
    <link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <script src="https://checkout.razorpay.com/v1/checkout.js"></script>
    <script src="https://sdk.cashfree.com/js/v3/cashfree.js"></script>
</head>
<body class="bg-gray-100 py-10">
    <?php
    // Get active payment gateways
    $this->load->model('Settings_model');
    $razorpay_settings = $this->Settings_model->get_active_razorpay_keys();
    $cashfree_settings = $this->Settings_model->get_active_cashfree_keys();

    $razorpay_active = $razorpay_settings['is_active'] && !empty($razorpay_settings['key_id']);
    $cashfree_active = $cashfree_settings['is_active'] && !empty($cashfree_settings['app_id']);
    ?>

    <div class="max-w-lg mx-auto bg-white shadow-md rounded-lg overflow-hidden">
        <div class="px-6 py-8">
            <h1 class="text-2xl font-semibold text-gray-800 mb-4">Online Payment</h1>
            <p class="text-gray-600 mb-6">Review your payment details and select a payment gateway:</p>

            <?php if ($this->session->flashdata('error')): ?>
            <div class="bg-red-100 border border-red-400 text-red-700 px-4 py-3 rounded mb-4">
                <?php echo $this->session->flashdata('error'); ?>
            </div>
            <?php endif; ?>

            <?php if ($this->session->flashdata('success')): ?>
            <div class="bg-green-100 border border-green-400 text-green-700 px-4 py-3 rounded mb-4">
                <?php echo $this->session->flashdata('success'); ?>
            </div>
            <?php endif; ?>

            <!-- Payment Breakdown Card -->
            <div class="bg-blue-50 border border-blue-200 rounded-lg p-4 mb-6">
                <h3 class="text-lg font-semibold text-blue-800 mb-3">Payment Breakdown</h3>
                <?php
                    $base_amount = floatval($payment['amount']);
                    $this->load->model('PaymentModel');
                    $tax_rate = $this->PaymentModel->get_tax_rate_for_payment($payment['id']);
                    $tax_amount = round($base_amount * ($tax_rate / 100), 2);
                    $total_amount = $base_amount + $tax_amount;
                ?>
                <div class="space-y-2">
                    <div class="flex justify-between">
                        <span class="text-gray-700">Base Amount:</span>
                        <span class="font-medium">₹<?php echo number_format($base_amount, 2); ?></span>
                    </div>
                    <?php if ($tax_rate > 0): ?>
                    <div class="flex justify-between">
                        <span class="text-gray-700">GST (18%):</span>
                        <span class="font-medium">₹<?php echo number_format($tax_amount, 2); ?></span>
                    </div>
                    <?php endif; ?>
                    <hr class="border-blue-200">
                    <div class="flex justify-between text-lg font-bold">
                        <span class="text-blue-800">Total Amount:</span>
                        <span class="text-blue-800">₹<?php echo number_format($total_amount, 2); ?></span>
                    </div>
                </div>
            </div>

            <form id="onlinePaymentForm" action="" method="POST">
                <input type="hidden" name="payment_id" value="<?php echo $payment['id']; ?>">
                <input type="hidden" name="user_id" value="<?php echo $this->session->userdata('id'); ?>">
                <input type="hidden" name="amount" value="<?php echo $payment['amount']; ?>">
                <input type="hidden" id="selected_gateway" name="gateway" value="">

                <div class="mb-4">
                    <label for="student_name" class="block text-gray-700 text-sm font-bold mb-2">Name</label>
                    <input type="text" id="student_name" name="student_name" class="shadow appearance-none border rounded w-full py-2 px-3 text-gray-700 leading-tight focus:outline-none focus:shadow-outline"
                           value="<?php echo $this->session->userdata('first_name') . ' ' . $this->session->userdata('last_name'); ?>"
                           required readonly>
                </div>

                <div class="mb-6">
                    <label for="amount" class="block text-gray-700 text-sm font-bold mb-2">You will pay<?php echo $tax_rate > 0 ? ' (including GST)' : ''; ?></label>
                    <input type="text" id="amount" name="amount_display" class="shadow appearance-none border rounded w-full py-2 px-3 text-gray-700 leading-tight focus:outline-none focus:shadow-outline font-bold text-lg"
                           value="₹<?php echo number_format($total_amount, 2); ?>"
                           required readonly>
                </div>

                <?php if ($razorpay_active && $cashfree_active): ?>
                    <!-- Gateway Selection -->
                    <div class="mb-6">
                        <label class="block text-gray-700 text-sm font-bold mb-3">Select Payment Gateway</label>
                        <div class="space-y-3">
                            <!-- Cashfree - Priority 1 -->
                            <div class="border-2 border-blue-500 bg-blue-50 rounded-lg p-4 cursor-pointer hover:border-blue-600 gateway-option" data-gateway="cashfree">
                                <div class="flex items-center justify-between">
                                    <div class="flex items-center">
                                        <input type="radio" name="gateway_radio" value="cashfree" class="mr-3" checked>
                                        <img src="https://cashfreelogo.cashfree.com/website/landings/homepage/cashfree10Logo.svg" alt="Cashfree" class="h-8 mr-3" onerror="this.style.display='none'">
                                        <div>
                                            <div class="font-semibold text-gray-800 flex items-center">
                                                Cashfree
                                                <span class="ml-2 text-xs bg-green-500 text-white px-2 py-1 rounded">Recommended</span>
                                            </div>
                                            <div class="text-sm text-gray-600">UPI, Cards, Wallets, Net Banking</div>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Razorpay - Priority 2 -->
                            <div class="border-2 border-gray-300 rounded-lg p-4 cursor-pointer hover:border-blue-500 gateway-option" data-gateway="razorpay">
                                <div class="flex items-center justify-between">
                                    <div class="flex items-center">
                                        <input type="radio" name="gateway_radio" value="razorpay" class="mr-3">
                                        <img src="https://razorpay.com/assets/razorpay-glyph.svg" alt="Razorpay" class="h-8 mr-3" onerror="this.style.display='none'">
                                        <div>
                                            <div class="font-semibold text-gray-800">Razorpay</div>
                                            <div class="text-sm text-gray-600">Credit/Debit Card, UPI, Net Banking</div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                <?php endif; ?>

                <button type="submit" class="bg-green-500 hover:bg-green-700 text-white font-bold py-3 px-4 rounded focus:outline-none focus:shadow-outline w-full text-lg">
                    Pay ₹<?php echo number_format($total_amount, 2); ?> Securely
                </button>

                <p class="text-xs text-gray-500 mt-3 text-center">
                    Secure payment<?php echo $tax_rate > 0 ? ' • 18% GST included' : ''; ?>
                </p>
            </form>
        </div>
    </div>
    <script>
    const razorpayActive = <?php echo $razorpay_active ? 'true' : 'false'; ?>;
    const cashfreeActive = <?php echo $cashfree_active ? 'true' : 'false'; ?>;
    const cashfreeEnv = '<?php echo $cashfree_settings['environment'] ?? 'test'; ?>';

    // Handle gateway selection UI
    document.querySelectorAll('.gateway-option').forEach(option => {
        option.addEventListener('click', function() {
            const gateway = this.getAttribute('data-gateway');
            document.querySelectorAll('.gateway-option').forEach(el => {
                el.classList.remove('border-blue-500', 'bg-blue-50');
                el.classList.add('border-gray-300');
            });
            this.classList.remove('border-gray-300');
            this.classList.add('border-blue-500', 'bg-blue-50');
            this.querySelector('input[type="radio"]').checked = true;
            document.getElementById('selected_gateway').value = gateway;
        });
    });

    // Auto-select gateway based on availability
    if (razorpayActive && cashfreeActive) {
        // Both active - Default to Cashfree (Priority 1)
        document.getElementById('selected_gateway').value = 'cashfree';
    } else if (razorpayActive && !cashfreeActive) {
        // Only Razorpay active
        document.getElementById('selected_gateway').value = 'razorpay';
    } else if (!razorpayActive && cashfreeActive) {
        // Only Cashfree active
        document.getElementById('selected_gateway').value = 'cashfree';
    }

    document.getElementById('onlinePaymentForm').onsubmit = function(e) {
        e.preventDefault();

        const formData = new FormData(this);
        const paymentId = formData.get('payment_id');
        const userId = formData.get('user_id');

        // Determine which gateway to use
        let selectedGateway = formData.get('gateway');

        // If only one gateway is active, use that one
        if (!razorpayActive && cashfreeActive) {
            selectedGateway = 'cashfree';
        } else if (razorpayActive && !cashfreeActive) {
            selectedGateway = 'razorpay';
        } else if (razorpayActive && cashfreeActive && !selectedGateway) {
            Swal.fire({
                icon: 'warning',
                title: 'Select Payment Gateway',
                text: 'Please select a payment gateway to continue.'
            });
            return false;
        }

        // Show loading indicator
        Swal.fire({
            title: 'Processing Payment',
            text: 'Initiating payment via ' + selectedGateway.charAt(0).toUpperCase() + selectedGateway.slice(1) + '...',
            allowOutsideClick: false,
            didOpen: () => {
                Swal.showLoading();
            }
        });

        if (selectedGateway === 'razorpay') {
            processRazorpayPayment(formData, paymentId, userId);
        } else if (selectedGateway === 'cashfree') {
            processCashfreePayment(formData, paymentId, userId);
        }

        return false;
    };

    function processRazorpayPayment(formData, paymentId, userId) {
        fetch('<?php echo base_url('payment/create_order'); ?>', {
            method: 'POST',
            body: formData
        })
        .then(response => {
            if (!response.ok) {
                throw new Error('Network response was not ok: ' + response.statusText);
            }
            return response.json();
        })
        .then(data => {
            if (data.order_id) {
                // Store security token for verification
                const securityToken = data.security_token;

                var options = {
                    "key": data.key,
                    "amount": data.amount,
                    "currency": "INR",
                    "name": "ArKnox",
                    "description": "Project Payment (Base: ₹" + data.base_amount + " + GST: ₹" + data.tax_amount + ")",
                    "order_id": data.order_id,
                    "handler": function (response) {
                        // Send payment details to server for verification and database updates
                        fetch('<?php echo base_url('payment/verify_payment'); ?>', {
                            method: 'POST',
                            headers: {
                                'Content-Type': 'application/json'
                            },
                            body: JSON.stringify({
                                razorpay_payment_id: response.razorpay_payment_id,
                                razorpay_order_id: response.razorpay_order_id,
                                razorpay_signature: response.razorpay_signature,
                                payment_id: paymentId,
                                user_id: userId,
                                security_token: securityToken // Include security token for verification
                            })
                        })
                        .then(verifyResponse => verifyResponse.json())
                        .then(verifyData => {
                            if (verifyData.success) {
                                // Store response token in localStorage for additional security
                                if (verifyData.response_token) {
                                    localStorage.setItem('payment_verification_token', verifyData.response_token);
                                }

                                // Check if email was sent
                                let emailMessage = '';
                                if (verifyData.email_sent) {
                                    emailMessage = 'A confirmation email has been sent to your registered email address.';
                                } else {
                                    emailMessage = 'Payment successful, but we could not send a confirmation email. Please check your dashboard for payment details.';
                                }

                                Swal.fire({
                                    icon: 'success',
                                    title: 'Payment Successful',
                                    html: 'Your payment was successful!<br>' +
                                          '<strong>Payment ID:</strong> ' + response.razorpay_payment_id + '<br>' +
                                          '<strong>Amount Paid:</strong> ₹' + data.total_amount + ' (including 18% GST)<br>' +
                                          '<strong>Base Amount:</strong> ₹' + data.base_amount + '<br>' +
                                          '<strong>GST Amount:</strong> ₹' + data.tax_amount + '<br><br>' +
                                          emailMessage
                                }).then(() => {
                                    window.location.href = '<?php echo base_url('users/pending_payment'); ?>';
                                });
                            } else {
                                Swal.fire({
                                    icon: 'error',
                                    title: 'Verification Failed',
                                    text: verifyData.error || 'Payment verification failed.'
                                });
                            }
                        })
                        .catch(err => {
                            console.error('Verification Error:', err);
                            Swal.fire({
                                icon: 'error',
                                title: 'Error',
                                text: 'Failed to verify payment. Please contact support.'
                            });
                        });
                    },
                    "prefill": {
                        "name": data.name,
                        "email": data.email,
                        "contact": data.phone_number
                    },
                    "theme": {
                        "color": "#3399cc"
                    }
                };
                var rzp1 = new Razorpay(options);
                rzp1.on('payment.failed', function (response) {
                    Swal.fire({
                        icon: 'error',
                        title: 'Payment Failed',
                        text: 'Payment failed. Please try again. Error: ' + response.error.description
                    });
                });
                rzp1.open();
            } else {
                Swal.fire({
                    icon: 'error',
                    title: 'Error',
                    text: data.error || 'Failed to initiate payment.'
                });
            }
        })
        .catch(err => {
            console.error('Error:', err);
            Swal.fire({
                icon: 'error',
                title: 'Error',
                text: 'An unexpected error occurred. Please try again.'
            });
        });

        return false;
    }

    function processCashfreePayment(formData, paymentId, userId) {
        fetch('<?php echo base_url('payment/create_cashfree_order'); ?>', {
            method: 'POST',
            body: formData
        })
        .then(response => {
            // Clone response to read it twice
            return response.clone().text().then(text => {
                // Try to parse as JSON
                try {
                    const data = JSON.parse(text);
                    return { ok: response.ok, status: response.status, data: data };
                } catch (e) {
                    throw new Error('Server returned invalid JSON. Please try again.');
                }
            });
        })
        .then(response => {
            const data = response.data;

            if (data.success && data.payment_session_id) {
                Swal.close();

                // Initialize Cashfree SDK
                const cashfree = Cashfree({
                    mode: cashfreeEnv === 'live' ? 'production' : 'sandbox'
                });

                // Create payment session options
                const checkoutOptions = {
                    paymentSessionId: data.payment_session_id,
                    returnUrl: '<?php echo base_url('payment/cashfree_callback'); ?>?order_id=' + data.order_id
                };

                // Open Cashfree checkout
                cashfree.checkout(checkoutOptions).then(result => {
                    if (result.error) {
                        Swal.fire({
                            icon: 'error',
                            title: 'Payment Failed',
                            text: result.error.message || 'Payment process was interrupted.'
                        });
                    }
                    if (result.redirect) {
                        // Redirect will be handled automatically
                    }
                });
            } else {
                Swal.fire({
                    icon: 'error',
                    title: 'Error',
                    text: data.error || 'Failed to initiate Cashfree payment.'
                });
            }
        })
        .catch(err => {
            Swal.fire({
                icon: 'error',
                title: 'Error',
                text: 'An unexpected error occurred with Cashfree. Please try again.'
            });
        });
    }
    </script>
</body>
</html>
