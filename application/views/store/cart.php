<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?= $title ?></title>

    <?php $this->load->view('headtop'); ?>

    <!-- SweetAlert2 -->
    <script src="<?php echo base_url('assets/js/sweetalert.min.js'); ?>"></script>

    <style>
        .cart-container {
            background: white;
            border-radius: 15px;
            box-shadow: 0 5px 15px rgba(0,0,0,0.1);
            padding: 30px;
            margin: 30px 0;
        }

        .cart-item {
            border: 1px solid #eee;
            border-radius: 10px;
            padding: 20px;
            margin-bottom: 20px;
            display: flex;
            align-items: center;
            gap: 20px;
        }

        .cart-item-image {
            width: 100px;
            height: 100px;
            background-size: cover;
            background-position: center;
            border-radius: 10px;
            flex-shrink: 0;
        }

        .cart-item-details {
            flex: 1;
        }

        .cart-item-title {
            font-size: 1.2rem;
            font-weight: 600;
            margin-bottom: 10px;
        }

        .cart-item-price {
            font-size: 1.5rem;
            font-weight: bold;
            color: #F25C05;
        }

        .original-price {
            font-size: 1rem;
            color: #999;
            text-decoration: line-through;
            margin-left: 10px;
        }

        .remove-btn {
            background: #dc3545;
            color: white;
            border: none;
            border-radius: 8px;
            padding: 10px 15px;
            cursor: pointer;
            transition: background 0.3s ease;
        }

        .remove-btn:hover {
            background: #c82333;
        }

        .cart-summary {
            background: #f8f9fa;
            border-radius: 10px;
            padding: 25px;
            margin-top: 30px;
        }

        .total-row {
            display: flex;
            justify-content: between;
            align-items: center;
            padding: 10px 0;
            border-bottom: 1px solid #dee2e6;
        }

        .total-row:last-child {
            border-bottom: none;
            font-size: 1.3rem;
            font-weight: bold;
            color: #F25C05;
        }

        .btn-primary {
            background-color: #F25C05;
            border-color: #F25C05;
            border-radius: 25px;
            padding: 12px 30px;
            font-weight: bold;
        }

        .btn-primary:hover {
            background-color: #d14d04;
            border-color: #d14d04;
        }

        .empty-cart {
            text-align: center;
            padding: 60px 20px;
        }

        .empty-cart i {
            font-size: 4rem;
            color: #dee2e6;
            margin-bottom: 20px;
        }

        /* Floating Cart Button */
        .floating-cart {
            position: fixed;
            right: 20px;
            bottom: 20px;
            z-index: 1000;
            background: #F25C05;
            color: white;
            border: none;
            border-radius: 50px;
            padding: 15px 20px;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
            cursor: pointer;
            transition: all 0.3s ease;
            min-width: 60px;
            min-height: 60px;
            display: flex;
            align-items: center;
            justify-content: center;
            text-decoration: none;
        }

        .floating-cart:hover {
            background: #d14d04;
            transform: scale(1.05);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.4);
            color: white;
            text-decoration: none;
        }

        .cart-count {
            position: absolute;
            top: -8px;
            right: -8px;
            background: #dc3545;
            color: white;
            border-radius: 50%;
            width: 24px;
            height: 24px;
            font-size: 12px;
            font-weight: bold;
            display: none;
            align-items: center;
            justify-content: center;
            min-width: 24px;
            text-align: center;
            line-height: 24px;
        }

        .floating-cart.has-items .cart-count {
            display: flex;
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
                <li class="breadcrumb-item active" aria-current="page">Shopping Cart</li>
            </ol>
        </nav>

        <div class="cart-container">
            <h2 class="mb-4">Shopping Cart</h2>

            <?php
            // Check if cart has actual products (excluding cart_total and total_items keys)
            $actual_products = array_filter($cart_contents, function($key) {
                return !in_array($key, ['cart_total', 'total_items']);
            }, ARRAY_FILTER_USE_KEY);
            ?>

            <?php if (!empty($actual_products)): ?>
                <!-- Cart Items -->
                <div id="cartItemsContainer">
                    <?php foreach ($cart_contents as $rowid => $item): ?>
                        <?php if ($rowid !== 'cart_total' && $rowid !== 'total_items'): ?>
                        <div class="cart-item" id="cart-item-<?= $rowid ?>">
                            <div class="cart-item-image" 
                                 style="background-image: url('<?= $item['options']['image'] ? base_url('uploads/store/products/' . $item['options']['image']) : base_url('assets/images/default-product.jpg') ?>')">
                            </div>
                            
                            <div class="cart-item-details">
                                <div class="cart-item-title"><?= htmlspecialchars($item['name']) ?></div>
                                <div class="cart-item-price">
                                    ₹<?= number_format($item['price'], 2) ?>
                                    <?php if (isset($item['options']['original_price']) && $item['options']['original_price'] > $item['price']): ?>
                                        <span class="original-price">₹<?= number_format($item['options']['original_price'], 2) ?></span>
                                    <?php endif; ?>
                                </div>
                                <small class="text-muted">Quantity: <?= $item['qty'] ?></small>
                            </div>
                            
                            <button class="remove-btn" onclick="removeFromCart('<?= $rowid ?>')">
                                <i class="fas fa-trash"></i> Remove
                            </button>
                        </div>
                        <?php endif; ?>
                    <?php endforeach; ?>
                </div>

                <!-- Cart Summary -->
                <div class="cart-summary">
                    <h4 class="mb-3">Order Summary</h4>
                    <div class="total-row">
                        <span>Subtotal:</span>
                        <span>₹<span id="cartSubtotal"><?= number_format($cart_total, 2) ?></span></span>
                    </div>
                    <div class="total-row">
                        <span>Tax (<?= $tax_rate ?>%):</span>
                        <span>₹<span id="cartTax"><?= number_format($tax_amount, 2) ?></span></span>
                    </div>
                    <div class="total-row">
                        <span>Total:</span>
                        <span>₹<span id="cartTotal"><?= number_format($total_with_tax, 2) ?></span></span>
                    </div>
                    
                    <div class="d-grid gap-2 mt-4">
                        <?php if ($this->session->userdata('logged_in')): ?>
                            <a href="<?= base_url('store/checkout') ?>" class="btn btn-primary btn-lg">
                                <i class="fas fa-credit-card"></i> Proceed to Checkout
                            </a>
                        <?php else: ?>
                            <a href="<?= base_url('login') ?>" class="btn btn-primary btn-lg">
                                <i class="fas fa-sign-in-alt"></i> Login to Checkout
                            </a>
                        <?php endif; ?>
                        <a href="<?= base_url('store') ?>" class="btn btn-outline-secondary">
                            <i class="fas fa-arrow-left"></i> Continue Shopping
                        </a>
                    </div>
                </div>

            <?php else: ?>
                <!-- Empty Cart -->
                <div class="empty-cart">
                    <i class="fas fa-shopping-cart"></i>
                    <h4>Your cart is empty</h4>
                    <p class="text-muted mb-4">Looks like you haven't added any products to your cart yet.</p>
                    <a href="<?= base_url('store') ?>" class="btn btn-primary">
                        <i class="fas fa-shopping-bag"></i> Start Shopping
                    </a>
                </div>
            <?php endif; ?>
        </div>
    </div>

    <!-- Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- Floating Cart Button -->
    <?php if ($this->session->userdata('logged_in')): ?>
    <a href="<?= base_url('store/cart') ?>" class="floating-cart" id="floatingCartPage">
        <i class="fas fa-shopping-cart"></i>
        <span class="cart-count" id="cartCountPage"><?= count($actual_products) ?></span>
    </a>
    <?php endif; ?>

    <!-- jQuery -->
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <!-- Bootstrap JS -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <!-- Main JS -->
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>

    <script>
        // Initialize cart display
        $(document).ready(function() {
            updateCartPageDisplay();
        });

        function updateCartPageDisplay() {
            const cartCount = <?= count($actual_products) ?>;
            $('#cartCountPage').text(cartCount);

            if (cartCount > 0) {
                $('#cartCountPage').show();
                $('#floatingCartPage').addClass('has-items');
            } else {
                $('#cartCountPage').hide();
                $('#floatingCartPage').removeClass('has-items');
            }
        }

        function removeFromCart(rowid) {
            Swal.fire({
                title: 'Remove Item?',
                text: 'Are you sure you want to remove this item from your cart?',
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#dc3545',
                cancelButtonColor: '#6c757d',
                confirmButtonText: 'Yes, remove it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?= base_url("store/remove-from-cart") ?>',
                        method: 'POST',
                        data: {
                            rowid: rowid
                        },
                        dataType: 'json',
                        success: function(response) {
                            if (response.success) {
                                // Remove item from display
                                $('#cart-item-' + rowid).fadeOut(300, function() {
                                    $(this).remove();
                                    
                                    // Update totals with tax calculation
                                    const subtotal = parseFloat(response.cart_total);
                                    const taxRate = <?= $tax_rate ?>;
                                    const taxAmount = (subtotal * taxRate) / 100;
                                    const totalWithTax = subtotal + taxAmount;

                                    $('#cartSubtotal').text(subtotal.toFixed(2));
                                    $('#cartTax').text(taxAmount.toFixed(2));
                                    $('#cartTotal').text(totalWithTax.toFixed(2));
                                    
                                    // Update floating cart count
                                    $('#cartCountPage').text(response.cart_count);
                                    if (response.cart_count > 0) {
                                        $('#cartCountPage').show();
                                        $('#floatingCartPage').addClass('has-items');
                                    } else {
                                        $('#cartCountPage').hide();
                                        $('#floatingCartPage').removeClass('has-items');
                                    }

                                    // Check if cart is empty
                                    if (response.cart_count === 0) {
                                        location.reload();
                                    }
                                });
                                
                                Swal.fire({
                                    icon: 'success',
                                    title: 'Removed!',
                                    text: response.message,
                                    toast: true,
                                    position: 'top-end',
                                    showConfirmButton: false,
                                    timer: 2000,
                                    timerProgressBar: true
                                });
                            } else {
                                Swal.fire({
                                    icon: 'error',
                                    title: 'Error',
                                    text: response.message
                                });
                            }
                        },
                        error: function() {
                            Swal.fire({
                                icon: 'error',
                                title: 'Error',
                                text: 'Error removing product from cart'
                            });
                        }
                    });
                }
            });
        }
    </script>
</body>
</html>
