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
        .product-gallery {
            overflow: hidden;
        }

        .main-image {
            height: 400px;
            background-size: contain;
            background-position: center;
            background-repeat: no-repeat;
            background-color: #f8f9fa;
            position: relative;
        }

        @media (max-width: 768px) {
            .main-image {
                height: 300px;
            }
        }

        .gallery-thumbnails {
            display: flex;
            gap: 8px;
            margin-top: 10px;
            flex-wrap: wrap;
            align-items: flex-start;
        }

        .thumbnail {
            width: 80px;
            height: 60px;
            background-size: cover;
            background-position: center;
            background-repeat: no-repeat;
            border-radius: 6px;
            cursor: pointer;
            border: 2px solid #e0e0e0;
            transition: all 0.3s ease;
            flex-shrink: 0;
            position: relative;
            overflow: hidden;
            display: block;
        }

        .thumbnail::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: rgba(0,0,0,0);
            transition: background 0.3s ease;
        }

        .thumbnail:hover::before {
            background: rgba(242, 92, 5, 0.1);
        }

        .thumbnail.active {
            border-color: #F25C05;
            box-shadow: 0 0 8px rgba(242, 92, 5, 0.3);
        }

        .thumbnail:hover {
            border-color: #F25C05;
            opacity: 0.9;
        }

        /* Responsive thumbnails */
        @media (max-width: 768px) {
            .thumbnail {
                width: 60px;
                height: 45px;
            }
            .gallery-thumbnails {
                gap: 6px;
            }
        }

        .product-info {
            background: white;
            border-radius: 15px;
            padding: 30px;
            box-shadow: 0 5px 15px rgba(0,0,0,0.1);
        }

        .price-section {
            background: #fff;
            padding: 0;
            margin: 20px 0;
        }

        .current-price {
            font-size: 2.5rem;
            font-weight: 700;
            color: #F25C05;
            line-height: 1.2;
            display: block;
        }

        .original-price {
            font-size: 1.1rem;
            color: #999;
            text-decoration: line-through;
            display: block;
            margin-top: 5px;
        }

        .discount-badge {
            background: #28a745;
            color: white;
            padding: 6px 12px;
            border-radius: 20px;
            font-size: 13px;
            font-weight: 600;
            display: inline-block;
            margin-left: 10px;
        }

        .price-info {
            display: flex;
            align-items: center;
            gap: 10px;
            margin-bottom: 8px;
            flex-wrap: wrap;
        }

        /* Mobile responsive pricing */
        @media (max-width: 768px) {
            .current-price {
                font-size: 2rem;
            }

            .original-price {
                font-size: 1rem;
            }

            .discount-badge {
                padding: 5px 10px;
                font-size: 12px;
                margin-left: 5px;
            }

            .price-info {
                gap: 8px;
            }
        }

        @media (max-width: 480px) {
            .current-price {
                font-size: 1.75rem;
            }

            .original-price {
                font-size: 0.95rem;
            }

            .discount-badge {
                padding: 4px 8px;
                font-size: 11px;
            }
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

        .feature-list {
            list-style: none;
            padding: 0;
        }

        .feature-list li {
            padding: 8px 0;
            border-bottom: 1px solid #eee;
        }

        .feature-list li:last-child {
            border-bottom: none;
        }

        .feature-list i {
            color: #F25C05;
            margin-right: 10px;
        }

        .tech-badge {
            background: #e9ecef;
            color: #495057;
            padding: 5px 12px;
            border-radius: 15px;
            font-size: 12px;
            margin: 3px;
            display: inline-block;
        }

        .related-products .card {
            border: none;
            border-radius: 10px;
            box-shadow: 0 3px 10px rgba(0,0,0,0.1);
            transition: transform 0.3s ease;
        }

        .related-products .card:hover {
            transform: translateY(-3px);
        }

        .product-tabs .nav-link {
            color: #666;
            border: none;
            border-bottom: 2px solid transparent;
        }

        .product-tabs .nav-link.active {
            color: #F25C05;
            border-bottom-color: #F25C05;
            background: none;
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
        }

        .floating-cart:hover {
            background: #d14d04;
            transform: translateY(-50%) scale(1.05);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.4);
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
        }

        .floating-cart.has-items .cart-count {
            display: flex;
        }

        /* Cart Sidebar */
        .cart-sidebar {
            position: fixed;
            right: -400px;
            top: 0;
            width: 400px;
            height: 100vh;
            background: white;
            box-shadow: -2px 0 10px rgba(0,0,0,0.1);
            z-index: 1001;
            transition: right 0.3s ease;
            overflow-y: auto;
        }

        .cart-sidebar.open {
            right: 0;
        }

        .cart-overlay {
            position: fixed;
            top: 0;
            left: 0;
            width: 100%;
            height: 100%;
            background: rgba(0,0,0,0.5);
            z-index: 1000;
            opacity: 0;
            visibility: hidden;
            transition: all 0.3s ease;
        }

        .cart-overlay.open {
            opacity: 1;
            visibility: visible;
        }

        .cart-header {
            padding: 20px;
            border-bottom: 1px solid #eee;
            background: #f8f9fa;
        }

        .cart-item {
            padding: 15px 20px;
            border-bottom: 1px solid #eee;
            display: flex;
            align-items: center;
            gap: 15px;
        }

        .cart-item-image {
            width: 60px;
            height: 45px;
            background-size: cover;
            background-position: center;
            background-repeat: no-repeat;
            border-radius: 8px;
            flex-shrink: 0;
            border: 2px solid #e0e0e0;
        }

        .cart-item-details {
            flex: 1;
        }

        .cart-item-title {
            font-weight: 600;
            margin-bottom: 5px;
            font-size: 14px;
        }

        .cart-item-price {
            color: #F25C05;
            font-weight: bold;
        }

        .cart-footer {
            padding: 20px;
            border-top: 1px solid #eee;
            background: #f8f9fa;
        }

        .remove-item {
            background: #dc3545;
            color: white;
            border: none;
            border-radius: 50%;
            width: 30px;
            height: 30px;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            transition: background 0.3s ease;
        }

        .remove-item:hover {
            background: #c82333;
        }

        /* Product Description Styling for CKEditor Content */
        .product-description {
            line-height: 1.6;
            color: #333;
        }

        .product-description h1,
        .product-description h2,
        .product-description h3,
        .product-description h4,
        .product-description h5,
        .product-description h6 {
            color: #2c3e50;
            margin-top: 1.5rem;
            margin-bottom: 1rem;
            font-weight: 600;
        }

        .product-description h1 {
            font-size: 2rem;
            border-bottom: 2px solid #F25C05;
            padding-bottom: 0.5rem;
        }

        .product-description h2 {
            font-size: 1.75rem;
            color: #F25C05;
        }

        .product-description h3 {
            font-size: 1.5rem;
        }

        .product-description p {
            margin-bottom: 1rem;
            text-align: justify;
        }

        .product-description ul,
        .product-description ol {
            margin-bottom: 1rem;
            padding-left: 2rem;
        }

        .product-description li {
            margin-bottom: 0.5rem;
        }

        .product-description strong {
            color: #2c3e50;
            font-weight: 600;
        }

        .product-description em {
            font-style: italic;
            color: #666;
        }

        .product-description blockquote {
            border-left: 4px solid #F25C05;
            padding-left: 1rem;
            margin: 1.5rem 0;
            background-color: #f8f9fa;
            padding: 1rem;
            border-radius: 0 5px 5px 0;
        }

        .product-description table {
            width: 100%;
            border-collapse: collapse;
            margin: 1rem 0;
        }

        .product-description table th,
        .product-description table td {
            border: 1px solid #ddd;
            padding: 0.75rem;
            text-align: left;
        }

        .product-description table th {
            background-color: #f8f9fa;
            font-weight: 600;
            color: #2c3e50;
        }

        .product-description a {
            color: #F25C05;
            text-decoration: none;
        }

        .product-description a:hover {
            color: #d63384;
            text-decoration: underline;
        }

        .product-description img {
            max-width: 100%;
            height: auto;
            border-radius: 8px;
            margin: 1rem 0;
            box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        }

        .product-description code {
            background-color: #f8f9fa;
            padding: 0.2rem 0.4rem;
            border-radius: 3px;
            font-family: 'Courier New', monospace;
            color: #e83e8c;
        }

        .product-description pre {
            background-color: #f8f9fa;
            padding: 1rem;
            border-radius: 5px;
            overflow-x: auto;
            margin: 1rem 0;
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
                <li class="breadcrumb-item"><a href="<?= base_url('store/category/' . url_title($product['category_name'], 'dash', TRUE)) ?>"><?= htmlspecialchars($product['category_name']) ?></a></li>
                <li class="breadcrumb-item active" aria-current="page"><?= htmlspecialchars($product['title']) ?></li>
            </ol>
        </nav>

        <div class="row">
            <!-- Product Gallery -->
            <div class="col-lg-6 mb-4">
                <div class="product-gallery">
                    <div class="main-image" id="mainImage"
                         style="background-image: url('<?= $product['featured_image'] ? base_url('uploads/store/products/' . $product['featured_image']) : base_url('assets/images/default-product.jpg') ?>')">
                    </div>

                    <?php if ($product['gallery_images']): ?>
                        <?php $gallery_images = json_decode($product['gallery_images'], true); ?>
                        <?php if ($gallery_images): ?>
                        <div class="gallery-thumbnails">
                            <div class="thumbnail active"
                                 style="background-image: url('<?= base_url('uploads/store/products/' . $product['featured_image']) ?>')"
                                 onclick="changeMainImage('<?= base_url('uploads/store/products/' . $product['featured_image']) ?>')">
                            </div>
                            <?php foreach ($gallery_images as $image): ?>
                            <div class="thumbnail"
                                 style="background-image: url('<?= base_url('uploads/store/products/' . $image) ?>')"
                                 onclick="changeMainImage('<?= base_url('uploads/store/products/' . $image) ?>')">
                            </div>
                            <?php endforeach; ?>
                        </div>
                        <?php endif; ?>
                    <?php endif; ?>
                </div>
            </div>

            <!-- Product Info -->
            <div class="col-lg-6">
                <div class="product-info">
                    <h1 class="mb-3"><?= htmlspecialchars($product['title']) ?></h1>

                    <div class="mb-3">
                        <span class="badge bg-secondary"><?= htmlspecialchars($product['category_name']) ?></span>
                        <?php if ($product['featured']): ?>
                            <span class="badge bg-warning text-dark">Featured</span>
                        <?php endif; ?>
                    </div>

                    <p class="text-muted mb-4"><?= nl2br(htmlspecialchars($product['short_description'])) ?></p>

                    <!-- Price Section -->
                    <div class="price-section">
                        <?php if ($product['discount_price']): ?>
                            <div class="price-info">
                                <span class="current-price">₹<?= number_format($product['discount_price'], 2) ?></span>
                                <?php
                                $discount_percent = round((($product['price'] - $product['discount_price']) / $product['price']) * 100);
                                ?>
                                <span class="discount-badge"><?= $discount_percent ?>% OFF</span>
                            </div>
                            <span class="original-price">₹<?= number_format($product['price'], 2) ?></span>
                        <?php else: ?>
                            <span class="current-price">₹<?= number_format($product['price'], 2) ?></span>
                        <?php endif; ?>
                        <div class="mt-2">
                            <small class="text-muted">One-time purchase • Lifetime access</small>
                        </div>
                    </div>

                    <!-- Purchase Section -->
                    <?php if ($user_purchased): ?>
                        <div class="alert alert-success">
                            <i class="fas fa-check-circle"></i> You already own this product!
                            <a href="<?= base_url('users/purchased-products') ?>" class="btn btn-success ms-2">
                                <i class="fas fa-download"></i> Download Now
                            </a>
                        </div>
                    <?php else: ?>
                        <div class="mb-4">
                            <?php if ($this->session->userdata('logged_in')): ?>
                                <div class="row g-2">
                                    <div class="col-6">
                                        <button class="btn btn-primary btn-lg w-100 rounded-pill" onclick="addToCart(<?= $product['id'] ?>)" style="padding: 12px 24px; font-weight: 600;">
                                            <i class="fas fa-cart-plus"></i> Add to Cart
                                        </button>
                                    </div>
                                    <div class="col-6">
                                        <button class="btn btn-outline-primary btn-lg w-100 rounded-pill" onclick="buyNow()" style="padding: 12px 24px; font-weight: 600; border-width: 2px;">
                                            <i class="fas fa-bolt"></i> Buy Now
                                        </button>
                                    </div>
                                </div>
                            <?php else: ?>
                                <div class="d-grid">
                                    <a href="<?= base_url('login') ?>" class="btn btn-primary btn-lg">
                                        <i class="fas fa-sign-in-alt"></i> Login to Purchase
                                    </a>
                                </div>
                            <?php endif; ?>
                        </div>
                    <?php endif; ?>

                    <!-- Product Stats -->
                    <div class="row text-center mb-4">
                        <div class="col-4">
                            <div class="border-end">
                                <h5 class="mb-0"><?= $product['downloads_count'] ?></h5>
                                <small class="text-muted">Downloads</small>
                            </div>
                        </div>
                        <div class="col-4">
                            <div class="border-end">
                                <h5 class="mb-0"><?= $product['version'] ?></h5>
                                <small class="text-muted">Version</small>
                            </div>
                        </div>
                        <div class="col-4">
                            <h5 class="mb-0"><?= $product['file_size'] ?: 'N/A' ?></h5>
                            <small class="text-muted">File Size</small>
                        </div>
                    </div>

                    <!-- Demo Link -->
                    <?php if ($product['demo_url']): ?>
                    <div class="mb-3">
                        <a href="<?= $product['demo_url'] ?>" target="_blank" class="btn btn-outline-primary">
                            <i class="fas fa-external-link-alt"></i> View Live Demo
                        </a>
                    </div>
                    <?php endif; ?>

                    <!-- Technologies -->
                    <?php if ($product['technologies']): ?>
                    <div class="mb-4">
                        <h6>Technologies Used:</h6>
                        <?php
                        $technologies = explode(',', $product['technologies']);
                        foreach ($technologies as $tech):
                        ?>
                            <span class="tech-badge"><?= trim(htmlspecialchars($tech)) ?></span>
                        <?php endforeach; ?>
                    </div>
                    <?php endif; ?>
                </div>
            </div>
        </div>

        <!-- Product Details Tabs -->
        <div class="row mt-5">
            <div class="col-12">
                <ul class="nav nav-tabs product-tabs" id="productTabs" role="tablist">
                    <li class="nav-item" role="presentation">
                        <button class="nav-link active" id="description-tab" data-bs-toggle="tab"
                                data-bs-target="#description" type="button" role="tab">Description</button>
                    </li>
                    <?php if ($product['features']): ?>
                    <li class="nav-item" role="presentation">
                        <button class="nav-link" id="features-tab" data-bs-toggle="tab"
                                data-bs-target="#features" type="button" role="tab">Features</button>
                    </li>
                    <?php endif; ?>
                    <?php if ($product['requirements']): ?>
                    <li class="nav-item" role="presentation">
                        <button class="nav-link" id="requirements-tab" data-bs-toggle="tab"
                                data-bs-target="#requirements" type="button" role="tab">Requirements</button>
                    </li>
                    <?php endif; ?>
                    <?php if (!empty($product_files)): ?>
                    <li class="nav-item" role="presentation">
                        <button class="nav-link" id="files-tab" data-bs-toggle="tab"
                                data-bs-target="#files" type="button" role="tab">Files Included</button>
                    </li>
                    <?php endif; ?>
                </ul>

                <div class="tab-content mt-4" id="productTabsContent">
                    <div class="tab-pane fade show active" id="description" role="tabpanel">
                        <div class="bg-white p-4 rounded">
                            <div class="product-description">
                                <?= $product['description'] ?>
                            </div>
                        </div>
                    </div>

                    <?php if ($product['features']): ?>
                    <div class="tab-pane fade" id="features" role="tabpanel">
                        <div class="bg-white p-4 rounded">
                            <ul class="feature-list">
                                <?php
                                $features = explode("\n", $product['features']);
                                foreach ($features as $feature):
                                    if (trim($feature)):
                                ?>
                                    <li><i class="fas fa-check"></i> <?= htmlspecialchars(trim($feature)) ?></li>
                                <?php
                                    endif;
                                endforeach;
                                ?>
                            </ul>
                        </div>
                    </div>
                    <?php endif; ?>

                    <?php if ($product['requirements']): ?>
                    <div class="tab-pane fade" id="requirements" role="tabpanel">
                        <div class="bg-white p-4 rounded">
                            <?= nl2br(htmlspecialchars($product['requirements'])) ?>
                        </div>
                    </div>
                    <?php endif; ?>

                    <?php if (!empty($product_files)): ?>
                    <div class="tab-pane fade" id="files" role="tabpanel">
                        <div class="bg-white p-4 rounded">
                            <div class="row">
                                <?php foreach ($product_files as $file): ?>
                                <div class="col-md-6 mb-3">
                                    <div class="d-flex align-items-center p-3 border rounded">
                                        <i class="fas fa-file-archive fa-2x text-primary me-3"></i>
                                        <div>
                                            <h6 class="mb-1"><?= htmlspecialchars($file['original_name']) ?></h6>
                                            <small class="text-muted">
                                                <?= ucfirst(str_replace('_', ' ', $file['file_type'])) ?> •
                                                <?= number_format($file['file_size'] / 1024 / 1024, 2) ?> MB
                                            </small>
                                        </div>
                                    </div>
                                </div>
                                <?php endforeach; ?>
                            </div>
                        </div>
                    </div>
                    <?php endif; ?>
                </div>
            </div>
        </div>
    </div>


    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- Floating Cart Button -->
    <?php if ($this->session->userdata('logged_in')): ?>
    <button class="floating-cart" onclick="toggleCart()" id="floatingCart">
        <i class="fas fa-shopping-cart"></i>
        <span class="cart-count" id="cartCount">0</span>
    </button>
    <?php endif; ?>

    <!-- Cart Overlay -->
    <div class="cart-overlay" id="cartOverlay" onclick="closeCart()"></div>

    <!-- Cart Sidebar -->
    <div class="cart-sidebar" id="cartSidebar">
        <div class="cart-header">
            <div class="d-flex justify-content-between align-items-center">
                <h5 class="mb-0">Shopping Cart</h5>
                <button class="btn-close" onclick="closeCart()"></button>
            </div>
        </div>

        <div id="cartItems">
            <!-- Cart items will be loaded here -->
        </div>

        <div class="cart-footer">
            <div class="d-flex justify-content-between align-items-center mb-3">
                <strong>Total: ₹<span id="cartTotal">0.00</span></strong>
            </div>
            <div class="d-grid gap-2">
                <button class="btn btn-primary" onclick="proceedToCheckout()" id="checkoutBtn">
                    <i class="fas fa-credit-card"></i> Proceed to Checkout
                </button>
                <button class="btn btn-outline-secondary" onclick="closeCart()">
                    Continue Shopping
                </button>
            </div>
        </div>
    </div>

    <!-- jQuery (necessary for Owl Carousel) -->
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <!-- Owl Carousel JS -->
    <script src="<?php echo base_url('assets/js/owl.carousel.min.js'); ?>"></script>
    <!-- Bootstrap JS and dependencies -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/popper.min.js'); ?>"></script>
    <!-- main js -->
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>

    <script>
        // Initialize cart on page load
        $(document).ready(function() {
            loadCartData();
        });

        function changeMainImage(imageUrl) {
            document.getElementById('mainImage').style.backgroundImage = `url('${imageUrl}')`;

            // Update active thumbnail
            document.querySelectorAll('.thumbnail').forEach(thumb => {
                thumb.classList.remove('active');
            });
            event.target.classList.add('active');
        }

        function addToCart(productId) {
            $.ajax({
                url: '<?= base_url("store/add-to-cart") ?>',
                method: 'POST',
                data: {
                    product_id: productId
                },
                dataType: 'json',
                success: function(response) {
                    if (response.success) {
                        // Show success toast
                        Swal.fire({
                            icon: 'success',
                            title: 'Added to Cart!',
                            text: response.message,
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
                            timer: 2000,
                            timerProgressBar: true
                        });

                        // Update cart display
                        loadCartData();
                    } else {
                        Swal.fire({
                            icon: 'error',
                            title: 'Error',
                            text: response.message,
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
                            timer: 3000,
                            timerProgressBar: true
                        });
                    }
                },
                error: function() {
                    Swal.fire({
                        icon: 'error',
                        title: 'Error',
                        text: 'Error adding product to cart',
                        toast: true,
                        position: 'top-end',
                        showConfirmButton: false,
                        timer: 3000,
                        timerProgressBar: true
                    });
                }
            });
        }

        function loadCartData() {
            $.ajax({
                url: '<?= base_url("store/get-cart-data") ?>',
                method: 'GET',
                dataType: 'json',
                success: function(response) {
                    if (response.success) {
                        updateCartDisplay(response.cart_contents, response.cart_total, response.cart_count);
                    }
                },
                error: function(xhr, status, error) {
                    // Silently handle errors
                }
            });
        }

        function updateCartDisplay(cartContents, cartTotal, cartCount) {
            // Update cart count
            $('#cartCount').text(cartCount);

            // Show/hide cart count badge
            if (cartCount > 0) {
                $('#cartCount').show();
                $('#floatingCart').addClass('has-items');
            } else {
                $('#cartCount').hide();
                $('#floatingCart').removeClass('has-items');
            }

            // Update cart total
            $('#cartTotal').text(parseFloat(cartTotal).toFixed(2));

            // Update cart items
            let cartItemsHtml = '';
            if (cartCount > 0) {
                Object.keys(cartContents).forEach(function(rowid) {
                    if (rowid !== 'cart_total' && rowid !== 'total_items') {
                        const item = cartContents[rowid];
                        const imageUrl = item.options.image ?
                            '<?= base_url("uploads/store/products/") ?>' + item.options.image :
                            '<?= base_url("assets/images/default-product.jpg") ?>';

                        cartItemsHtml += `
                            <div class="cart-item">
                                <div class="cart-item-image" style="background-image: url('${imageUrl}')"></div>
                                <div class="cart-item-details">
                                    <div class="cart-item-title">${item.name}</div>
                                    <div class="cart-item-price">₹${parseFloat(item.price).toFixed(2)}</div>
                                </div>
                                <button class="remove-item" onclick="removeFromCart('${rowid}')">
                                    <i class="fas fa-times"></i>
                                </button>
                            </div>
                        `;
                    }
                });
            } else {
                cartItemsHtml = '<div class="text-center py-4"><p class="text-muted">Your cart is empty</p></div>';
            }

            $('#cartItems').html(cartItemsHtml);

            // Enable/disable checkout button
            $('#checkoutBtn').prop('disabled', cartCount === 0);
        }

        function removeFromCart(rowid) {
            $.ajax({
                url: '<?= base_url("store/remove-from-cart") ?>',
                method: 'POST',
                data: {
                    rowid: rowid
                },
                dataType: 'json',
                success: function(response) {
                    if (response.success) {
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

                        // Update cart display
                        loadCartData();
                    } else {
                        Swal.fire({
                            icon: 'error',
                            title: 'Error',
                            text: response.message,
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
                            timer: 3000,
                            timerProgressBar: true
                        });
                    }
                },
                error: function() {
                    Swal.fire({
                        icon: 'error',
                        title: 'Error',
                        text: 'Error removing product from cart',
                        toast: true,
                        position: 'top-end',
                        showConfirmButton: false,
                        timer: 3000,
                        timerProgressBar: true
                    });
                }
            });
        }

        function toggleCart() {
            const sidebar = document.getElementById('cartSidebar');
            const overlay = document.getElementById('cartOverlay');

            sidebar.classList.toggle('open');
            overlay.classList.toggle('open');
        }

        function closeCart() {
            const sidebar = document.getElementById('cartSidebar');
            const overlay = document.getElementById('cartOverlay');

            sidebar.classList.remove('open');
            overlay.classList.remove('open');
        }

        function proceedToCheckout() {
            window.location.href = '<?= base_url("store/checkout") ?>';
        }

        function buyNow() {
            // Show loading indicator
            Swal.fire({
                title: 'Processing...',
                text: 'Adding product to cart',
                allowOutsideClick: false,
                allowEscapeKey: false,
                showConfirmButton: false,
                didOpen: () => {
                    Swal.showLoading();
                }
            });

            // Add to cart and proceed to checkout
            $.ajax({
                url: '<?= base_url("store/add-to-cart") ?>',
                method: 'POST',
                data: {
                    product_id: <?= $product['id'] ?>
                },
                dataType: 'json',
                success: function(response) {
                    if (response.success) {
                        // Proceed to payment
                        createOrder();
                    } else {
                        Swal.close();
                        Swal.fire({
                            icon: 'error',
                            title: 'Error',
                            text: response.message,
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
                            timer: 3000,
                            timerProgressBar: true
                        });
                    }
                },
                error: function() {
                    Swal.close();
                    Swal.fire({
                        icon: 'error',
                        title: 'Error',
                        text: 'Error adding product to cart',
                        toast: true,
                        position: 'top-end',
                        showConfirmButton: false,
                        timer: 3000,
                        timerProgressBar: true
                    });
                }
            });
        }

        function createOrder() {
            // Update loading message
            Swal.update({
                title: 'Creating Order...',
                text: 'Please wait while we prepare your order'
            });

            $.ajax({
                url: '<?= base_url("store/payment/create-order") ?>',
                method: 'POST',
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
                            text: response.error || 'Failed to create order',
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
                            timer: 3000,
                            timerProgressBar: true
                        });
                    }
                },
                error: function() {
                    Swal.close();
                    Swal.fire({
                        icon: 'error',
                        title: 'Error',
                        text: 'Error creating order',
                        toast: true,
                        position: 'top-end',
                        showConfirmButton: false,
                        timer: 3000,
                        timerProgressBar: true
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
                "description": orderData.product_title,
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
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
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
                            text: result.error || 'Payment verification failed',
                            toast: true,
                            position: 'top-end',
                            showConfirmButton: false,
                            timer: 4000,
                            timerProgressBar: true
                        });
                    }
                },
                error: function() {
                    Swal.close();
                    Swal.fire({
                        icon: 'error',
                        title: 'Verification Error',
                        text: 'Error verifying payment',
                        toast: true,
                        position: 'top-end',
                        showConfirmButton: false,
                        timer: 3000,
                        timerProgressBar: true
                    });
                }
            });
        }
    </script>
</body>
</html>
