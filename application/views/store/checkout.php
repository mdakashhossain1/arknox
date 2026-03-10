<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?= $title ?></title>

    <?php $this->load->view('headtop'); ?>

    <!-- Razorpay -->
    <script src="https://checkout.razorpay.com/v1/checkout.js"></script>

    <!-- SweetAlert2 -->
    <script src="<?php echo base_url('assets/js/sweetalert.min.js'); ?>"></script>

    <style>
        .checkout-container {
            background: white;
            border-radius: 15px;
            box-shadow: 0 5px 15px rgba(0,0,0,0.1);
            padding: 30px;
            margin: 30px 0;
        }

        .order-summary {
            background: #f8f9fa;
            border-radius: 10px;
            padding: 25px;
            margin-bottom: 30px;
        }

        .order-item {
            display: flex;
            align-items: center;
            gap: 15px;
            padding: 15px 0;
            border-bottom: 1px solid #dee2e6;
        }

        .order-item:last-child {
            border-bottom: none;
        }

        .order-item-image {
            width: 60px;
            height: 60px;
            background-size: cover;
            background-position: center;
            border-radius: 8px;
            flex-shrink: 0;
        }

        .order-item-details {
            flex: 1;
        }

        .order-item-title {
            font-weight: 600;
            margin-bottom: 5px;
        }

        .order-item-price {
            color: #F25C05;
            font-weight: bold;
        }

        .total-section {
            border-top: 2px solid #F25C05;
            padding-top: 20px;
            margin-top: 20px;
        }

        .total-row {
            display: flex;
            justify-content: space-between;
            align-items: center;
            padding: 8px 0;
        }

        .total-row.final {
            font-size: 1.3rem;
            font-weight: bold;
            color: #F25C05;
        }

        .btn-primary {
            background-color: #F25C05;
            border-color: #F25C05;
            border-radius: 25px;
            padding: 15px 40px;
            font-weight: bold;
            font-size: 1.1rem;
        }

        .btn-primary:hover {
            background-color: #d14d04;
            border-color: #d14d04;
        }

        .payment-methods {
            background: white;
            border: 1px solid #dee2e6;
            border-radius: 10px;
            padding: 20px;
            margin-bottom: 20px;
        }

        .payment-method {
            display: flex;
            align-items: center;
            gap: 10px;
            padding: 10px;
            border: 1px solid #dee2e6;
            border-radius: 8px;
            margin-bottom: 10px;
            cursor: pointer;
            transition: all 0.3s ease;
        }

        .payment-method:hover {
            border-color: #F25C05;
            background: #fff5f0;
        }

        .payment-method.selected {
            border-color: #F25C05;
            background: #fff5f0;
        }

        .security-info {
            background: #e8f5e8;
            border: 1px solid #c3e6c3;
            border-radius: 8px;
            padding: 15px;
            margin-bottom: 20px;
        }
    </style>
</head>
<body>
    <!-- Navigation -->
    <?php $this->load->view('head'); ?>

    <div class="container my-5">
        <!-- Breadcrumb -->
        <nav aria-label="breadcrumb" class="mb-4">
            <ol class="breadcrumb">
                <li class="breadcrumb-item"><a href="<?= base_url() ?>">Home</a></li>
                <li class="breadcrumb-item"><a href="<?= base_url('store') ?>">Store</a></li>
                <li class="breadcrumb-item"><a href="<?= base_url('store/cart') ?>">Cart</a></li>
                <li class="breadcrumb-item active" aria-current="page">Checkout</li>
            </ol>
        </nav>

        <div class="row">
            <div class="col-lg-8">
                <div class="checkout-container">
                    <h2 class="mb-4">Checkout</h2>

                    <!-- Security Info -->
                    <div class="security-info">
                        <div class="d-flex align-items-center">
                            <i class="fas fa-shield-alt text-success me-2"></i>
                            <strong>Secure Checkout</strong>
                        </div>
                        <small class="text-muted">Your payment information is encrypted and secure.</small>
                    </div>

                    <!-- Payment Methods -->
                    <div class="payment-methods">
                        <h5 class="mb-3">Payment Method</h5>
                        
                        <div class="payment-method selected" data-method="razorpay">
                            <input type="radio" name="payment_method" value="razorpay" checked>
                            <div>
                                <strong>Razorpay</strong>
                                <div class="text-muted small">Credit Card, Debit Card, Net Banking, UPI, Wallets</div>
                            </div>
                        </div>
                    </div>

                    <!-- Terms and Conditions -->
                    <div class="form-check mb-4">
                        <input class="form-check-input" type="checkbox" id="agreeTerms" required>
                        <label class="form-check-label" for="agreeTerms">
                            I agree to the <a href="#" target="_blank">Terms and Conditions</a> and <a href="#" target="_blank">Privacy Policy</a>
                        </label>
                    </div>

                    <!-- Place Order Button -->
                    <div class="d-grid">
                        <button class="btn btn-primary btn-lg" onclick="processPayment()" id="placeOrderBtn">
                            <i class="fas fa-credit-card"></i> Place Order & Pay
                        </button>
                    </div>
                </div>
            </div>

            <div class="col-lg-4">
                <!-- Order Summary -->
                <div class="order-summary">
                    <h5 class="mb-3">Order Summary</h5>
                    
                    <!-- Order Items -->
                    <?php foreach ($cart_contents as $rowid => $item): ?>
                        <?php if ($rowid !== 'cart_total' && $rowid !== 'total_items'): ?>
                        <div class="order-item">
                            <div class="order-item-image" 
                                 style="background-image: url('<?= $item['options']['image'] ? base_url('uploads/store/products/' . $item['options']['image']) : base_url('assets/images/default-product.jpg') ?>')">
                            </div>
                            
                            <div class="order-item-details">
                                <div class="order-item-title"><?= htmlspecialchars($item['name']) ?></div>
                                <div class="order-item-price">₹<?= number_format($item['price'], 2) ?></div>
                            </div>
                        </div>
                        <?php endif; ?>
                    <?php endforeach; ?>

                    <!-- Total Section -->
                    <div class="total-section">
                        <div class="total-row">
                            <span>Subtotal:</span>
                            <span>₹<?= number_format($cart_total, 2) ?></span>
                        </div>
                        <div class="total-row">
                            <span>Tax (<?= $tax_rate ?>%):</span>
                            <span>₹<?= number_format($tax_amount, 2) ?></span>
                        </div>
                        <div class="total-row final">
                            <span>Total:</span>
                            <span>₹<?= number_format($total_with_tax, 2) ?></span>
                        </div>
                    </div>

                    <!-- Benefits -->
                    <div class="mt-4">
                        <h6>What you get:</h6>
                        <ul class="list-unstyled">
                            <li><i class="fas fa-check text-success me-2"></i> Instant download access</li>
                            <li><i class="fas fa-check text-success me-2"></i> Lifetime updates</li>
                            <li><i class="fas fa-check text-success me-2"></i> Full source code</li>
                            <li><i class="fas fa-check text-success me-2"></i> Documentation included</li>
                        </ul>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- jQuery -->
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <!-- Bootstrap JS -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <!-- Main JS -->
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>

    <script>
        // Payment method selection
        $('.payment-method').click(function() {
            $('.payment-method').removeClass('selected');
            $(this).addClass('selected');
            $(this).find('input[type="radio"]').prop('checked', true);
        });

        function processPayment() {
            // Check if terms are agreed
            if (!$('#agreeTerms').is(':checked')) {
                Swal.fire({
                    icon: 'warning',
                    title: 'Terms Required',
                    text: 'Please agree to the terms and conditions to proceed.'
                });
                return;
            }

            // Show loading
            Swal.fire({
                title: 'Processing...',
                text: 'Creating your order',
                allowOutsideClick: false,
                allowEscapeKey: false,
                showConfirmButton: false,
                didOpen: () => {
                    Swal.showLoading();
                }
            });

            // Create order with tax information
            $.ajax({
                url: '<?= base_url("store/payment/create-order") ?>',
                method: 'POST',
                data: {
                    tax_rate: <?= $tax_rate ?>,
                    tax_amount: <?= $tax_amount ?>,
                    total_with_tax: <?= $total_with_tax ?>
                },
                dataType: 'json',
                success: function(response) {
                    if (response.order_id) {
                        Swal.close();
                        initiatePayment(response);
                    } else {
                        Swal.close();
                        Swal.fire({
                            icon: 'error',
                            title: 'Order Failed',
                            text: response.error || 'Failed to create order'
                        });
                    }
                },
                error: function() {
                    Swal.close();
                    Swal.fire({
                        icon: 'error',
                        title: 'Error',
                        text: 'Error creating order'
                    });
                }
            });
        }

        function initiatePayment(orderData) {
            var options = {
                "key": orderData.key,
                "amount": orderData.amount,
                "currency": "INR",
                "name": "ArKnox Store",
                "description": "Source Code Purchase",
                "order_id": orderData.order_id,
                "handler": function (response) {
                    verifyPayment(response, orderData.store_order_id);
                },
                "prefill": {
                    "name": orderData.name,
                    "email": orderData.email,
                    "contact": orderData.phone_number
                },
                "theme": {
                    "color": "#F25C05"
                }
            };

            var rzp = new Razorpay(options);
            rzp.open();
        }

        function verifyPayment(response, storeOrderId) {
            // Show verification loading
            Swal.fire({
                title: 'Verifying Payment...',
                text: 'Please wait while we verify your payment',
                allowOutsideClick: false,
                allowEscapeKey: false,
                showConfirmButton: false,
                didOpen: () => {
                    Swal.showLoading();
                }
            });

            $.ajax({
                url: '<?= base_url("store/payment/verify") ?>',
                method: 'POST',
                data: JSON.stringify({
                    razorpay_payment_id: response.razorpay_payment_id,
                    razorpay_order_id: response.razorpay_order_id,
                    razorpay_signature: response.razorpay_signature,
                    store_order_id: storeOrderId
                }),
                contentType: 'application/json',
                dataType: 'json',
                success: function(result) {
                    if (result.success) {
                        Swal.fire({
                            icon: 'success',
                            title: 'Payment Successful!',
                            text: 'Redirecting to your downloads...',
                            timer: 2000,
                            timerProgressBar: true
                        }).then(() => {
                            window.location.href = result.redirect_url;
                        });
                    } else {
                        Swal.close();
                        Swal.fire({
                            icon: 'error',
                            title: 'Payment Verification Failed',
                            text: result.error || 'Payment verification failed'
                        });
                    }
                },
                error: function() {
                    Swal.close();
                    Swal.fire({
                        icon: 'error',
                        title: 'Verification Error',
                        text: 'Error verifying payment'
                    });
                }
            });
        }
    </script>
</body>
</html>
