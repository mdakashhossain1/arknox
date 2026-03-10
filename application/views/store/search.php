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
        .store-hero {
            background: linear-gradient(135deg, #F25C05 0%, #e04e02 100%);
            color: white;
            padding: 80px 0;
            text-align: center;
        }

        .product-card {
            border: none;
            border-radius: 15px;
            box-shadow: 0 5px 15px rgba(0,0,0,0.1);
            transition: transform 0.3s ease, box-shadow 0.3s ease;
            overflow: hidden;
            margin-bottom: 30px;
        }

        .product-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 10px 25px rgba(0,0,0,0.15);
        }

        .product-image {
            height: 200px;
            background-size: cover;
            background-position: center;
            position: relative;
        }

        .product-badge {
            position: absolute;
            top: 10px;
            right: 10px;
            background: #F25C05;
            color: white;
            padding: 5px 10px;
            border-radius: 20px;
            font-size: 12px;
            font-weight: bold;
        }

        .price-section {
            display: flex;
            align-items: center;
            gap: 10px;
        }

        .current-price {
            font-size: 1.5rem;
            font-weight: bold;
            color: #F25C05;
        }

        .original-price {
            font-size: 1rem;
            color: #999;
            text-decoration: line-through;
        }

        .btn-primary {
            background-color: #F25C05;
            border-color: #F25C05;
            border-radius: 25px;
            padding: 10px 25px;
        }

        .btn-primary:hover {
            background-color: #d14d04;
            border-color: #d14d04;
        }

        .category-filter {
            background: white;
            border-radius: 10px;
            padding: 20px;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
            margin-bottom: 30px;
        }

        .search-box {
            border-radius: 25px;
            border: 2px solid #F25C05;
            padding: 10px 20px;
        }

        .search-box:focus {
            border-color: #d14d04;
            box-shadow: 0 0 0 0.2rem rgba(242, 92, 5, 0.25);
        }

        .search-results-header {
            background: white;
            border-radius: 10px;
            padding: 20px;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
            margin-bottom: 30px;
        }

        .search-term {
            color: #F25C05;
            font-weight: bold;
        }

        .no-results {
            text-align: center;
            padding: 60px 20px;
            background: white;
            border-radius: 15px;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
        }

        .no-results i {
            font-size: 4rem;
            color: #ddd;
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

        .breadcrumb {
            background: transparent;
            padding: 0;
            margin-bottom: 20px;
        }

        .breadcrumb-item a {
            color: #F25C05;
            text-decoration: none;
        }

        .breadcrumb-item.active {
            color: #6c757d;
        }
    </style>
</head>
<body>
    <!-- Navigation -->
    <?php $this->load->view('head'); ?>

    <!-- Hero Section -->
    <section class="store-hero">
        <div class="container">
            <h1 class="display-4 fw-bold mb-4">Search Results</h1>
            <p class="lead mb-4">Find the perfect source code for your project</p>
            <div class="row justify-content-center">
                <div class="col-md-6">
                    <form action="<?= base_url('store/search') ?>" method="GET" class="d-flex">
                        <input type="text" name="q" class="form-control search-box me-2"
                               placeholder="Search for source codes..."
                               value="<?= htmlspecialchars($search_term) ?>">
                        <button type="submit" class="btn btn-light">
                            <i class="fas fa-search"></i>
                        </button>
                    </form>
                </div>
            </div>
        </div>
    </section>

    <div class="container my-5">
        <!-- Breadcrumb -->
        <nav aria-label="breadcrumb">
            <ol class="breadcrumb">
                <li class="breadcrumb-item"><a href="<?= base_url() ?>">Home</a></li>
                <li class="breadcrumb-item"><a href="<?= base_url('store') ?>">Store</a></li>
                <li class="breadcrumb-item active" aria-current="page">Search Results</li>
            </ol>
        </nav>

        <!-- Search Results Header -->
        <?php if (!empty($search_term)): ?>
        <div class="search-results-header">
            <div class="row align-items-center">
                <div class="col-md-8">
                    <h4 class="mb-2">Search Results for "<span class="search-term"><?= htmlspecialchars($search_term) ?></span>"</h4>
                    <p class="text-muted mb-0">
                        <?php if (!empty($products)): ?>
                            Found <?= count($products) ?> product(s) matching your search
                            <?php if ($total_pages > 1): ?>
                                (Page <?= $current_page ?> of <?= $total_pages ?>)
                            <?php endif; ?>
                        <?php else: ?>
                            No products found matching your search
                        <?php endif; ?>
                    </p>
                </div>
                <div class="col-md-4 text-end">
                    <a href="<?= base_url('store') ?>" class="btn btn-outline-primary">
                        <i class="fas fa-arrow-left"></i> Back to Store
                    </a>
                </div>
            </div>
        </div>
        <?php endif; ?>

        <!-- Category Filter -->
        <div class="category-filter">
            <h5 class="mb-3">Browse by Category</h5>
            <div class="row">
                <div class="col-md-2 mb-2">
                    <a href="<?= base_url('store') ?>" class="btn btn-outline-primary w-100">All Products</a>
                </div>
                <?php foreach ($categories as $category): ?>
                <div class="col-md-2 mb-2">
                    <a href="<?= base_url('store/category/' . $category['slug']) ?>"
                       class="btn btn-outline-primary w-100"><?= htmlspecialchars($category['name']) ?></a>
                </div>
                <?php endforeach; ?>
            </div>
        </div>

        <!-- Search Results -->
        <?php if (!empty($search_term)): ?>
            <?php if (!empty($products)): ?>
            <section>
                <div class="row">
                    <?php foreach ($products as $product): ?>
                    <div class="col-lg-4 col-md-6">
                        <div class="card product-card">
                            <div class="product-image"
                                 style="background-image: url('<?= $product['featured_image'] ? base_url('uploads/store/products/' . $product['featured_image']) : base_url('assets/images/default-product.jpg') ?>')">
                                <?php if ($product['featured']): ?>
                                    <span class="product-badge">Featured</span>
                                <?php endif; ?>
                            </div>
                            <div class="card-body">
                                <h5 class="card-title"><?= htmlspecialchars($product['title']) ?></h5>
                                <p class="card-text text-muted"><?= character_limiter(strip_tags($product['short_description']), 100) ?></p>

                                <div class="d-flex justify-content-between align-items-start mb-3">
                                    <div class="price-section">
                                        <?php if ($product['discount_price']): ?>
                                            <div class="current-price">₹<?= number_format($product['discount_price'], 2) ?></div>
                                            <div class="original-price">₹<?= number_format($product['price'], 2) ?></div>
                                        <?php else: ?>
                                            <div class="current-price">₹<?= number_format($product['price'], 2) ?></div>
                                        <?php endif; ?>
                                    </div>
                                    <small class="text-muted">
                                        <i class="fas fa-download"></i> <?= $product['downloads_count'] ?> downloads
                                    </small>
                                </div>

                                <div class="mb-2">
                                    <?php if ($this->session->userdata('logged_in')): ?>
                                    <div class="row g-1">
                                        <div class="col-6">
                                            <a href="<?= base_url('store/product/' . $product['slug']) ?>"
                                               class="btn btn-primary btn-sm w-100 rounded-pill" style="padding: 8px 16px; font-weight: 600;">View Details</a>
                                        </div>
                                        <div class="col-6">
                                            <button class="btn btn-outline-primary btn-sm w-100 rounded-pill" onclick="addToCartFromStore(<?= $product['id'] ?>)" style="padding: 8px 16px; font-weight: 600; border-width: 2px;">
                                                <i class="fas fa-cart-plus"></i> Add to Cart
                                            </button>
                                        </div>
                                    </div>
                                    <?php else: ?>
                                    <div class="d-grid">
                                        <a href="<?= base_url('store/product/' . $product['slug']) ?>"
                                           class="btn btn-primary btn-sm rounded-pill">View Details</a>
                                    </div>
                                    <?php endif; ?>
                                </div>
                            </div>
                        </div>
                    </div>
                    <?php endforeach; ?>
                </div>

                <!-- Pagination -->
                <?php if ($pagination): ?>
                <div class="d-flex justify-content-center mt-4">
                    <?= $pagination ?>
                </div>
                <?php endif; ?>
            </section>

            <?php else: ?>
            <!-- No Results -->
            <div class="no-results">
                <i class="fas fa-search"></i>
                <h4>No products found</h4>
                <p class="text-muted mb-4">We couldn't find any products matching "<strong><?= htmlspecialchars($search_term) ?></strong>"</p>
                <div class="row justify-content-center">
                    <div class="col-md-6">
                        <h6>Try searching for:</h6>
                        <ul class="list-unstyled">
                            <li>• Different keywords or phrases</li>
                            <li>• More general terms</li>
                            <li>• Check spelling and try again</li>
                            <li>• Browse our categories above</li>
                        </ul>
                    </div>
                </div>
                <a href="<?= base_url('store') ?>" class="btn btn-primary mt-3">
                    <i class="fas fa-arrow-left"></i> Browse All Products
                </a>
            </div>
            <?php endif; ?>
        <?php else: ?>
        <!-- Empty Search -->
        <div class="no-results">
            <i class="fas fa-search"></i>
            <h4>Enter a search term</h4>
            <p class="text-muted mb-4">Please enter a search term to find products</p>
            <a href="<?= base_url('store') ?>" class="btn btn-primary">
                <i class="fas fa-arrow-left"></i> Browse All Products
            </a>
        </div>
        <?php endif; ?>
    </div>

    <!-- Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- Floating Cart Button -->
    <?php if ($this->session->userdata('logged_in')): ?>
    <a href="<?= base_url('store/cart') ?>" class="floating-cart" id="floatingCartStore">
        <i class="fas fa-shopping-cart"></i>
        <span class="cart-count" id="cartCountStore">0</span>
    </a>
    <?php endif; ?>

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
        // Load cart data on page load
        $(document).ready(function() {
            if ($('#floatingCartStore').length > 0) {
                loadStoreCartData();
            }

            // Auto-focus search box if no search term
            <?php if (empty($search_term)): ?>
            $('.search-box').focus();
            <?php endif; ?>

            // Handle search form submission
            $('form').on('submit', function(e) {
                var searchTerm = $('input[name="q"]').val().trim();
                if (searchTerm === '') {
                    e.preventDefault();
                    Swal.fire({
                        icon: 'warning',
                        title: 'Search Required',
                        text: 'Please enter a search term',
                        toast: true,
                        position: 'top-end',
                        showConfirmButton: false,
                        timer: 2000,
                        timerProgressBar: true
                    });
                    $('input[name="q"]').focus();
                }
            });
        });

        function loadStoreCartData() {
            $.ajax({
                url: '<?= base_url("store/get-cart-data") ?>',
                method: 'GET',
                dataType: 'json',
                success: function(response) {
                    if (response.success) {
                        updateStoreCartDisplay(response.cart_count);
                    }
                },
                error: function() {
                    // Silently handle errors
                }
            });
        }

        function updateStoreCartDisplay(cartCount) {
            $('#cartCountStore').text(cartCount);

            if (cartCount > 0) {
                $('#cartCountStore').show();
                $('#floatingCartStore').addClass('has-items');
            } else {
                $('#cartCountStore').hide();
                $('#floatingCartStore').removeClass('has-items');
            }
        }

        function addToCartFromStore(productId) {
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
                        loadStoreCartData();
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
    </script>
</body>
</html>
