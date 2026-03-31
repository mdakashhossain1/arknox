<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title><?php echo isset($title) ? $title : 'Blog Post - Arknox'; ?></title>
    <?php if (isset($meta_description)): ?>
        <meta name="description" content="<?php echo htmlspecialchars($meta_description); ?>">
    <?php endif; ?>
    <?php $this->load->view('headtop'); ?>
    <!-- Custom fonts for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- Custom styles for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
    
    <!-- Custom styles for blog post -->
    <style>
        .post-title {
            font-size: 1.25rem !important;
            font-weight: 600 !important;
        }
        .post-content {
            font-size: 0.875rem !important;
        }
        .post-content h1, .post-content h2, .post-content h3, 
        .post-content h4, .post-content h5, .post-content h6 {
            font-size: 1.1rem !important;
            font-weight: 600 !important;
        }
        .post-content p, .post-content li, .post-content span {
            font-size: 0.875rem !important;
        }
        .post-meta {
            font-size: 0.8rem !important;
        }
    </style>
</head>

<body>
    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <div class="container-fluid py-5">
        <div class="container">
            <div class="row">
                <!-- Main Content -->
                <div class="col-lg-8">
                    <article class="blog-post-single">
                        <!-- Breadcrumb -->
                        <nav aria-label="breadcrumb" class="mb-4">
                            <ol class="breadcrumb">
                                <li class="breadcrumb-item"><a href="<?php echo base_url(); ?>">Home</a></li>
                                <li class="breadcrumb-item"><a href="<?php echo base_url('blog'); ?>">Blog</a></li>
                                <?php if ($post['category_name']): ?>
                                    <li class="breadcrumb-item">
                                        <a href="<?php echo base_url('blog/category/' . $post['category_slug']); ?>">
                                            <?php echo htmlspecialchars($post['category_name']); ?>
                                        </a>
                                    </li>
                                <?php endif; ?>
                                <li class="breadcrumb-item active" aria-current="page">
                                    <?php echo character_limiter(htmlspecialchars($post['title']), 50); ?>
                                </li>
                            </ol>
                        </nav>

                        <!-- Featured Image -->
                        <?php if ($post['featured_image']): ?>
                            <div class="featured-image mb-4">
                                <img src="<?php echo base_url('uploads/blog/' . $post['featured_image']); ?>"
                                    class="img-fluid rounded shadow" alt="<?php echo htmlspecialchars($post['title']); ?>"
                                    style="width: 100%; height: 400px; object-fit: cover;">
                            </div>
                        <?php endif; ?>

                        <!-- Post Header -->
                        <header class="post-header mb-4">
                            <h1 class="post-title mb-3 h3"><?php echo htmlspecialchars($post['title']); ?></h1>

                            <div class="post-meta d-flex flex-wrap align-items-center mb-3 small">
                                <span class="text-muted me-3">
                                    <i class="fas fa-calendar-alt me-1"></i>
                                    <?php echo date('F d, Y', strtotime($post['published_at'] ?: $post['created_at'])); ?>
                                </span>

                                <?php if ($post['author_name']): ?>
                                    <span class="text-muted me-3">
                                        <i class="fas fa-user me-1"></i>
                                        By <?php echo htmlspecialchars($post['author_name']); ?>
                                    </span>
                                <?php endif; ?>

                                <?php if ($post['category_name']): ?>
                                    <span class="me-3">
                                        <i class="fas fa-folder me-1"></i>
                                        <a href="<?php echo base_url('blog/category/' . $post['category_slug']); ?>"
                                            class="text-primary text-decoration-none">
                                            <?php echo htmlspecialchars($post['category_name']); ?>
                                        </a>
                                    </span>
                                <?php endif; ?>

                                <span class="text-muted">
                                    <i class="fas fa-eye me-1"></i>
                                    <?php echo $post['views']; ?> views
                                </span>
                            </div>

                            <!-- Tags -->
                            <?php if (!empty($post['tags'])): ?>
                                <div class="post-tags mb-4">
                                    <?php foreach ($post['tags'] as $tag): ?>
                                        <a href="<?php echo base_url('blog/tag/' . $tag['slug']); ?>"
                                            class="badge bg-light text-dark text-decoration-none me-2 mb-1">
                                            #<?php echo htmlspecialchars($tag['name']); ?>
                                        </a>
                                    <?php endforeach; ?>
                                </div>
                            <?php endif; ?>
                        </header>

                        <!-- Post Content -->
                        <div class="post-content text-justify text-dark small">
                            <?php echo $post['content']; ?>
                        </div>

                        <!-- Social Share -->
                        <div class="social-share mt-5 pt-4 border-top">
                            <h5 class="mb-3">Share this post:</h5>
                            <div class="d-flex gap-2">
                                <a href="https://www.facebook.com/sharer/sharer.php?u=<?php echo urlencode(current_url()); ?>"
                                    target="_blank" class="btn btn-outline-primary btn-sm">
                                    <i class="fab fa-facebook-f me-1"></i> Facebook
                                </a>
                                <a href="https://twitter.com/intent/tweet?url=<?php echo urlencode(current_url()); ?>&text=<?php echo urlencode($post['title']); ?>"
                                    target="_blank" class="btn btn-outline-info btn-sm">
                                    <i class="fab fa-twitter me-1"></i> Twitter
                                </a>
                                <a href="https://www.linkedin.com/sharing/share-offsite/?url=<?php echo urlencode(current_url()); ?>"
                                    target="_blank" class="btn btn-outline-primary btn-sm">
                                    <i class="fab fa-linkedin-in me-1"></i> LinkedIn
                                </a>
                                <a href="https://wa.me/?text=<?php echo urlencode($post['title'] . ' - ' . current_url()); ?>"
                                    target="_blank" class="btn btn-outline-success btn-sm">
                                    <i class="fab fa-whatsapp me-1"></i> WhatsApp
                                </a>
                            </div>
                        </div>
                    </article>

                    <!-- Related Posts -->
                    <?php if (!empty($related_posts)): ?>
                        <section class="related-posts mt-5 pt-5 border-top">
                            <h3 class="mb-4">Related Posts</h3>
                            <div class="row">
                                <?php foreach (array_slice($related_posts, 0, 3) as $related_post): ?>
                                    <div class="col-md-4 mb-4">
                                        <div class="card border-0 shadow-sm h-100">
                                            <?php if ($related_post['featured_image']): ?>
                                                <img src="<?php echo base_url('uploads/blog/' . $related_post['featured_image']); ?>"
                                                    class="card-img-top"
                                                    alt="<?php echo htmlspecialchars($related_post['title']); ?>"
                                                    style="height: 200px; object-fit: cover;">
                                            <?php endif; ?>
                                            <div class="card-body d-flex flex-column">
                                                <h6 class="card-title">
                                                    <a href="<?php echo base_url('blog/post/' . $related_post['slug']); ?>"
                                                        class="text-dark text-decoration-none">
                                                        <?php echo character_limiter(htmlspecialchars($related_post['title']), 60); ?>
                                                    </a>
                                                </h6>
                                                <p class="card-text text-muted small flex-grow-1">
                                                    <?php
                                                    $excerpt = $related_post['excerpt'] ?: strip_tags($related_post['content']);
                                                    echo character_limiter($excerpt, 100);
                                                    ?>
                                                </p>
                                                <small class="text-muted">
                                                    <?php echo date('M d, Y', strtotime($related_post['published_at'] ?: $related_post['created_at'])); ?>
                                                </small>
                                            </div>
                                        </div>
                                    </div>
                                <?php endforeach; ?>
                            </div>
                        </section>
                    <?php endif; ?>
                </div>

                <!-- Sidebar -->
                <div class="col-lg-4">
                    <div class="blog-sidebar">
                        <!-- Search -->
                        <div class="card mb-4">
                            <div class="card-header">
                                <h5 class="mb-0">Search Blog</h5>
                            </div>
                            <div class="card-body">
                                <form action="<?php echo base_url('blog/search'); ?>" method="get">
                                    <div class="input-group">
                                        <input type="text" name="q" class="form-control" placeholder="Search posts...">
                                        <button class="btn btn-primary" type="submit">
                                            <i class="fas fa-search"></i>
                                        </button>
                                    </div>
                                </form>
                            </div>
                        </div>

                        <!-- Categories -->
                        <?php if (!empty($categories)): ?>
                            <div class="card mb-4">
                                <div class="card-header">
                                    <h5 class="mb-0">Categories</h5>
                                </div>
                                <div class="card-body">
                                    <ul class="list-unstyled mb-0">
                                        <?php foreach ($categories as $category): ?>
                                            <li class="mb-2">
                                                <a href="<?php echo base_url('blog/category/' . $category['slug']); ?>"
                                                    class="text-decoration-none">
                                                    <i class="fas fa-folder me-2"></i>
                                                    <?php echo htmlspecialchars($category['name']); ?>
                                                </a>
                                            </li>
                                        <?php endforeach; ?>
                                    </ul>
                                </div>
                            </div>
                        <?php endif; ?>

                        <!-- Recent Posts -->
                        <?php if (!empty($recent_posts)): ?>
                            <div class="card mb-4">
                                <div class="card-header">
                                    <h5 class="mb-0">Recent Posts</h5>
                                </div>
                                <div class="card-body">
                                    <?php foreach ($recent_posts as $recent_post): ?>
                                        <?php if ($recent_post['id'] != $post['id']): // Don't show current post ?>
                                            <div class="d-flex mb-3">
                                                <?php if ($recent_post['featured_image']): ?>
                                                    <img src="<?php echo base_url('uploads/blog/' . $recent_post['featured_image']); ?>"
                                                        class="me-3 rounded"
                                                        alt="<?php echo htmlspecialchars($recent_post['title']); ?>"
                                                        style="width: 60px; height: 60px; object-fit: cover;">
                                                <?php endif; ?>
                                                <div>
                                                    <h6 class="mb-1">
                                                        <a href="<?php echo base_url('blog/post/' . $recent_post['slug']); ?>"
                                                            class="text-dark text-decoration-none">
                                                            <?php echo character_limiter(htmlspecialchars($recent_post['title']), 50); ?>
                                                        </a>
                                                    </h6>
                                                    <small class="text-muted">
                                                        <?php echo date('M d, Y', strtotime($recent_post['published_at'] ?: $recent_post['created_at'])); ?>
                                                    </small>
                                                </div>
                                            </div>
                                        <?php endif; ?>
                                    <?php endforeach; ?>
                                </div>
                            </div>
                        <?php endif; ?>
                    </div>
                </div>
            </div>
        </div>
    </div>



    <!-- Load footer -->
    <?php $this->load->view('footer'); ?>

    <!-- Google reCAPTCHA -->
    <script src="https://www.google.com/recaptcha/api.js" async defer></script>

    <script src="<?php echo base_url('assets/js/sweetalert.min.js'); ?>"></script>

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