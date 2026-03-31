<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title><?php echo isset($title) ? $title : 'Blog Search - Arknox'; ?></title>
    <?php if (isset($meta_description)): ?>
        <meta name="description" content="<?php echo htmlspecialchars($meta_description); ?>">
    <?php endif; ?>
    <?php $this->load->view('headtop'); ?>
        <!-- Custom fonts for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet" type="text/css">
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- Custom styles for this template-->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
</head>

<body>
    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

<div class="container-fluid py-5">
    <div class="container">
        <div class="row">
            <!-- Main Content -->
            <div class="col-lg-8">
                <div class="row">
                    <div class="col-12">
                        <!-- Breadcrumb -->
                        <nav aria-label="breadcrumb" class="mb-4">
                            <ol class="breadcrumb">
                                <li class="breadcrumb-item"><a href="<?php echo base_url(); ?>">Home</a></li>
                                <li class="breadcrumb-item"><a href="<?php echo base_url('blog'); ?>">Blog</a></li>
                                <li class="breadcrumb-item active" aria-current="page">Search Results</li>
                            </ol>
                        </nav>

                        <!-- Search Header -->
                        <div class="search-header mb-5">
                            <h1 class="mb-3">
                                <i class="fas fa-search me-2 text-primary"></i>
                                Search Results
                            </h1>
                            <?php if ($search_query): ?>
                                <p class="lead text-muted">
                                    Results for: "<strong><?php echo htmlspecialchars($search_query); ?></strong>"
                                    <?php if (!empty($posts)): ?>
                                        <span class="badge bg-primary ms-2"><?php echo count($posts); ?> found</span>
                                    <?php endif; ?>
                                </p>
                            <?php endif; ?>
                            <hr>
                        </div>

                        <!-- Search Form -->
                        <div class="search-form-section mb-5">
                            <div class="card border-0 shadow-sm">
                                <div class="card-body">
                                    <form action="<?php echo base_url('blog/search'); ?>" method="get">
                                        <div class="input-group input-group-lg">
                                            <input type="text" name="q" 
                                                   class="form-control <?php echo isset($validation_errors['q']) ? 'is-invalid' : ''; ?>"
                                                   placeholder="Search blog posts..."
                                                   value="<?php echo htmlspecialchars($search_query); ?>">
                                            <button class="btn btn-primary" type="submit">
                                                <i class="fas fa-search me-1"></i> Search
                                            </button>
                                            <?php if(isset($validation_errors['q'])): ?>
                                                <div class="invalid-feedback d-block w-100 mt-2">
                                                    <?php echo $validation_errors['q']; ?>
                                                </div>
                                            <?php endif; ?>
                                        </div>
                                    </form>
                                </div>
                            </div>
                        </div>

                        <?php if (!empty($posts)): ?>
                            <div class="row g-3">
                                <?php foreach ($posts as $post): ?>
                                    <div class="col-lg-6 col-md-6 col-sm-12 mb-3">
                                        <article class="blog-post h-100">
                                            <div class="card border-0 shadow-sm h-100">
                                                <?php if ($post['featured_image']): ?>
                                                    <img src="<?php echo base_url('uploads/blog/' . $post['featured_image']); ?>"
                                                         class="card-img-top" alt="<?php echo htmlspecialchars($post['title']); ?>"
                                                         style="height: 150px; object-fit: cover;">
                                                <?php endif; ?>

                                                <div class="card-body d-flex flex-column p-3">
                                                    <div class="blog-meta mb-2 d-flex flex-wrap align-items-center">
                                                        <small class="text-muted me-3">
                                                            <i class="fas fa-calendar-alt me-1"></i>
                                                            <?php echo date('M d, Y', strtotime($post['published_at'] ?: $post['created_at'])); ?>
                                                        </small>
                                                        <?php if ($post['category_name']): ?>
                                                            <small class="me-3">
                                                                <a href="<?php echo base_url('blog/category/' . $post['category_slug']); ?>"
                                                                   class="text-primary text-decoration-none">
                                                                    <i class="fas fa-folder me-1"></i>
                                                                    <?php echo htmlspecialchars($post['category_name']); ?>
                                                                </a>
                                                            </small>
                                                        <?php endif; ?>
                                                        <small class="text-muted">
                                                            <i class="fas fa-eye me-1"></i>
                                                            <?php echo $post['views']; ?> views
                                                        </small>
                                                    </div>

                                                    <h3 class="card-title h6 mb-2">
                                                        <a href="<?php echo base_url('blog/post/' . $post['slug']); ?>"
                                                           class="text-dark text-decoration-none">
                                                            <?php echo character_limiter(htmlspecialchars($post['title']), 50); ?>
                                                        </a>
                                                    </h3>

                                                    <p class="card-text text-muted text-justify flex-grow-1 small">
                                                        <?php
                                                        $excerpt = $post['excerpt'] ?: strip_tags($post['content']);
                                                        echo character_limiter($excerpt, 80);
                                                        ?>
                                                    </p>

                                                    <?php if (!empty($post['tags'])): ?>
                                                        <div class="blog-tags mb-2">
                                                            <?php foreach (array_slice($post['tags'], 0, 2) as $tag): ?>
                                                                <a href="<?php echo base_url('blog/tag/' . $tag['slug']); ?>"
                                                                   class="badge bg-light text-dark text-decoration-none me-1 mb-1 small">
                                                                    #<?php echo htmlspecialchars($tag['name']); ?>
                                                                </a>
                                                            <?php endforeach; ?>
                                                        </div>
                                                    <?php endif; ?>

                                                    <div class="mt-auto">
                                                        <a href="<?php echo base_url('blog/post/' . $post['slug']); ?>"
                                                           class="btn btn-primary btn-sm w-100">
                                                            Read More <i class="fas fa-arrow-right ms-1"></i>
                                                        </a>
                                                    </div>
                                                </div>
                                            </div>
                                        </article>
                                    </div>
                                <?php endforeach; ?>
                            </div>

                        <?php elseif ($search_query): ?>
                            <div class="text-center py-5">
                                <i class="fas fa-search fa-3x text-muted mb-3"></i>
                                <h3 class="text-muted">No results found</h3>
                                <p class="text-muted">
                                    Sorry, we couldn't find any posts matching "<strong><?php echo htmlspecialchars($search_query); ?></strong>".
                                </p>
                                <div class="mt-4">
                                    <h5>Try:</h5>
                                    <ul class="list-unstyled text-muted">
                                        <li>• Checking your spelling</li>
                                        <li>• Using different keywords</li>
                                        <li>• Using more general terms</li>
                                        <li>• Browsing our categories</li>
                                    </ul>
                                </div>
                                <a href="<?php echo base_url('blog'); ?>" class="btn btn-primary mt-3">
                                    <i class="fas fa-arrow-left me-1"></i> Back to Blog
                                </a>
                            </div>
                        <?php else: ?>
                            <div class="text-center py-5">
                                <i class="fas fa-search fa-3x text-muted mb-3"></i>
                                <h3 class="text-muted">Enter a search term</h3>
                                <p class="text-muted">Use the search box above to find blog posts.</p>
                            </div>
                        <?php endif; ?>
                    </div>
                </div>
            </div>

            <!-- Sidebar -->
            <div class="col-lg-4">
                <div class="blog-sidebar">
                    <!-- Categories -->
                    <?php if (!empty($categories)): ?>
                        <div class="card mb-4">
                            <div class="card-header">
                                <h5 class="mb-0">Browse Categories</h5>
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
                                    <div class="d-flex mb-3">
                                        <?php if ($recent_post['featured_image']): ?>
                                            <img src="<?php echo base_url('uploads/blog/' . $recent_post['featured_image']); ?>"
                                                 class="me-3 rounded" alt="<?php echo htmlspecialchars($recent_post['title']); ?>"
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
                                <?php endforeach; ?>
                            </div>
                        </div>
                    <?php endif; ?>

                    <!-- Search Tips -->
                    <div class="card mb-4">
                        <div class="card-header">
                            <h5 class="mb-0">Search Tips</h5>
                        </div>
                        <div class="card-body">
                            <ul class="list-unstyled mb-0 small text-muted">
                                <li class="mb-2">• Use specific keywords</li>
                                <li class="mb-2">• Try different word combinations</li>
                                <li class="mb-2">• Check spelling and try synonyms</li>
                                <li>• Browse categories for related content</li>
                            </ul>
                        </div>
                    </div>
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
