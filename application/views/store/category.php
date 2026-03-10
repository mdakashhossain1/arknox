<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?= $title ?></title>
    
    <?php $this->load->view('headtop'); ?>
    
    <style>
        .category-hero {
            background: linear-gradient(135deg, #F25C05 0%, #e04e02 100%);
            color: white;
            padding: 60px 0;
            text-align: center;
        }
        
        .product-card {
            border: none;
            border-radius: 15px;
            box-shadow: 0 5px 15px rgba(0,0,0,0.1);
            transition: transform 0.3s ease, box-shadow 0.3s ease;
            margin-bottom: 30px;
            overflow: hidden;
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
            border-radius: 15px;
            font-size: 12px;
            font-weight: bold;
        }
        
        .price-section {
            display: flex;
            align-items: center;
            gap: 10px;
        }
        
        .current-price {
            font-size: 1.25rem;
            font-weight: bold;
            color: #F25C05;
        }
        
        .original-price {
            text-decoration: line-through;
            color: #6c757d;
            font-size: 0.9rem;
        }
        
        .tech-badge {
            background: #e9ecef;
            color: #495057;
            padding: 3px 8px;
            border-radius: 10px;
            font-size: 11px;
            margin: 2px;
        }
        
        .btn-primary {
            background-color: #F25C05;
            border-color: #F25C05;
            border-radius: 25px;
        }
        
        .btn-primary:hover {
            background-color: #d14d04;
            border-color: #d14d04;
        }
        
        .category-filter {
            background: white;
            padding: 20px;
            border-radius: 15px;
            box-shadow: 0 5px 15px rgba(0,0,0,0.1);
            margin-bottom: 30px;
        }
    </style>
</head>
<body>
    <!-- Navigation -->
    <?php $this->load->view('head'); ?>
    
    <!-- Category Hero -->
    <section class="category-hero">
        <div class="container">
            <h1 class="display-4 fw-bold mb-3"><?= htmlspecialchars($category['name']) ?></h1>
            <?php if (!empty($category['description'])): ?>
                <p class="lead"><?= htmlspecialchars($category['description']) ?></p>
            <?php endif; ?>
            <nav aria-label="breadcrumb" class="mt-4">
                <ol class="breadcrumb justify-content-center">
                    <li class="breadcrumb-item"><a href="<?= base_url() ?>" class="text-white">Home</a></li>
                    <li class="breadcrumb-item"><a href="<?= base_url('store') ?>" class="text-white">Store</a></li>
                    <li class="breadcrumb-item active text-white" aria-current="page"><?= htmlspecialchars($category['name']) ?></li>
                </ol>
            </nav>
        </div>
    </section>
    
    <div class="container my-5">
        <!-- Category Filter -->
        <div class="category-filter">
            <h5 class="mb-3">Browse Categories</h5>
            <div class="row">
                <div class="col-md-2 mb-2">
                    <a href="<?= base_url('store') ?>" class="btn btn-outline-primary w-100">All Products</a>
                </div>
                <?php foreach ($categories as $cat): ?>
                <div class="col-md-2 mb-2">
                    <a href="<?= base_url('store/category/' . $cat['slug']) ?>" 
                       class="btn <?= ($cat['id'] == $category['id']) ? 'btn-primary' : 'btn-outline-primary' ?> w-100">
                        <?= htmlspecialchars($cat['name']) ?>
                    </a>
                </div>
                <?php endforeach; ?>
            </div>
        </div>
        
        <!-- Products Section -->
        <div class="row">
            <?php if (!empty($products)): ?>
                <?php foreach ($products as $product): ?>
                <div class="col-lg-4 col-md-6 mb-4">
                    <div class="card product-card h-100">
                        <div class="product-image" 
                             style="background-image: url('<?= $product['featured_image'] ? base_url('uploads/store/products/' . $product['featured_image']) : base_url('assets/images/default-product.jpg') ?>');">
                            <?php if ($product['featured']): ?>
                                <span class="product-badge">Featured</span>
                            <?php endif; ?>
                        </div>
                        
                        <div class="card-body d-flex flex-column">
                            <h5 class="card-title"><?= character_limiter(htmlspecialchars($product['title']), 50) ?></h5>
                            <p class="card-text text-muted flex-grow-1">
                                <?= character_limiter(strip_tags($product['short_description']), 100) ?>
                            </p>
                            
                            <!-- Technologies -->
                            <?php if (!empty($product['technologies'])): ?>
                                <div class="mb-3">
                                    <?php 
                                    $techs = explode(',', $product['technologies']);
                                    foreach (array_slice($techs, 0, 3) as $tech): 
                                    ?>
                                        <span class="tech-badge"><?= trim(htmlspecialchars($tech)) ?></span>
                                    <?php endforeach; ?>
                                    <?php if (count($techs) > 3): ?>
                                        <span class="tech-badge">+<?= count($techs) - 3 ?> more</span>
                                    <?php endif; ?>
                                </div>
                            <?php endif; ?>
                            
                            <!-- Price and Actions -->
                            <div class="d-flex justify-content-between align-items-center">
                                <div class="price-section">
                                    <?php if (!empty($product['discount_price'])): ?>
                                        <span class="current-price">₹<?= number_format($product['discount_price'], 2) ?></span>
                                        <span class="original-price">₹<?= number_format($product['price'], 2) ?></span>
                                    <?php else: ?>
                                        <span class="current-price">₹<?= number_format($product['price'], 2) ?></span>
                                    <?php endif; ?>
                                </div>
                                <div>
                                    <a href="<?= base_url('store/product/' . $product['slug']) ?>" 
                                       class="btn btn-primary btn-sm">
                                        View Details
                                    </a>
                                </div>
                            </div>
                            
                            <!-- Stats -->
                            <div class="mt-3 pt-3 border-top">
                                <div class="row text-center">
                                    <div class="col-6">
                                        <small class="text-muted">
                                            <i class="fas fa-download"></i> <?= $product['downloads_count'] ?> downloads
                                        </small>
                                    </div>
                                    <div class="col-6">
                                        <?php if (!empty($product['demo_url'])): ?>
                                            <a href="<?= htmlspecialchars($product['demo_url']) ?>" target="_blank" 
                                               class="text-decoration-none">
                                                <small><i class="fas fa-external-link-alt"></i> Live Demo</small>
                                            </a>
                                        <?php endif; ?>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
                <?php endforeach; ?>
            <?php else: ?>
                <div class="col-12">
                    <div class="text-center py-5">
                        <i class="fas fa-box-open fa-3x text-muted mb-3"></i>
                        <h4>No Products Found</h4>
                        <p class="text-muted">No products are available in this category at the moment.</p>
                        <a href="<?= base_url('store') ?>" class="btn btn-primary">
                            <i class="fas fa-arrow-left"></i> Browse All Products
                        </a>
                    </div>
                </div>
            <?php endif; ?>
        </div>
        
        <!-- Pagination -->
        <?php if (!empty($pagination)): ?>
            <div class="row">
                <div class="col-12">
                    <div class="d-flex justify-content-center mt-4">
                        <?= $pagination ?>
                    </div>
                </div>
            </div>
        <?php endif; ?>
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
</body>
</html>
