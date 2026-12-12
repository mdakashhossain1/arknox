<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?php echo $title; ?></title>
    <?php $this->view('headtop'); ?>
    <style>
        .search-header {
            background-color: #f9f9f9;
            padding: 40px 0;
            border-bottom: 1px solid #e9ecef;
        }
        .search-result-item {
            border: none;
            border-radius: 10px;
            padding: 20px;
            margin-bottom: 20px;
            transition: all 0.3s ease;
            box-shadow: 0px 4px 8px rgba(0, 0, 0, 0.1);
        }
        .search-result-item:hover {
            box-shadow: 0 8px 25px rgba(0,0,0,0.15);
            transform: translateY(-3px);
        }
        .result-type-badge {
            font-size: 0.75rem;
            padding: 4px 8px;
            border-radius: 12px;
        }
        .result-title {
            color: var(--primary-color);
            text-decoration: none;
            font-weight: bold;
            font-family: 'Karla', sans-serif;
            font-size: 1.2rem;
            line-height: 1.5;
        }
        .result-title:hover {
            color: #F25C05;
            text-decoration: none;
        }
        .result-description {
            color: #6c757d;
            margin: 10px 0;
            line-height: 1.6;
        }
        .result-meta {
            font-size: 0.9rem;
            color: #6c757d;
        }
        .search-stats {
            background-color: #f8f9fa;
            padding: 15px;
            border-radius: 10px;
            margin-bottom: 30px;
            border-left: 4px solid #F25C05;
        }
        .no-results {
            text-align: center;
            padding: 60px 20px;
        }
        .no-results i {
            font-size: 4rem;
            color: #F25C05;
            margin-bottom: 20px;
        }
        .search-suggestions {
            background-color: #fff3e0;
            border-left: 4px solid #F25C05;
            padding: 15px;
            margin-top: 20px;
            border-radius: 0 10px 10px 0;
        }
        .btn-primary {
            background-color: #F25C05;
            border: none;
            padding: 10px 20px;
            border-radius: 25px;
        }
        .btn-primary:hover {
            background-color: #e64a19;
        }
        .btn-outline-primary {
            color: #F25C05;
            border-color: #F25C05;
            border-radius: 25px;
        }
        .btn-outline-primary:hover {
            background-color: #F25C05;
            border-color: #F25C05;
        }
        .search-form-card {
            border: none;
            box-shadow: 0px 4px 8px rgba(0, 0, 0, 0.1);
            border-radius: 10px;
        }
    </style>
</head>

<body>
    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- Search Header -->
    <section class="search-header">
        <div class="container">
            <div class="row justify-content-center">
                <div class="col-lg-8">
                    <!-- Breadcrumb -->
                    <nav aria-label="breadcrumb" class="mb-4">
                        <ol class="breadcrumb">
                            <li class="breadcrumb-item"><a href="<?php echo base_url(); ?>">Home</a></li>
                            <li class="breadcrumb-item active" aria-current="page">Search Results</li>
                        </ol>
                    </nav>

                    <h2 class="text-center mb-4"
                        style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.5rem; line-height: 1.5; padding: 10px;">
                        <i class="fas fa-search me-2" style="color: #F25C05;"></i>
                        Search Results
                    </h2>

                    <!-- Search Form -->
                    <div class="card search-form-card mb-4">
                        <div class="card-body">
                            <form action="<?php echo base_url('search'); ?>" method="GET">
                                <div class="input-group input-group-lg">
                                    <input type="text" name="q" class="form-control"
                                           placeholder="Search pages, blog, store..."
                                           value="<?php echo htmlspecialchars($search_query); ?>" autofocus>
                                    <button type="submit" class="btn btn-primary">
                                        <i class="fas fa-search me-1"></i> Search
                                    </button>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- Search Results -->
    <section class="py-5">
        <div class="container">
            <div class="row justify-content-center">
                <div class="col-lg-8">
                    <?php if (!empty($search_query)): ?>
                        <!-- Search Statistics -->
                        <div class="search-stats">
                            <div class="row align-items-center">
                                <div class="col-md-8">
                                    <h5 class="mb-0" style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif;">
                                        <i class="fas fa-search me-2" style="color: #F25C05;"></i>
                                        Search results for: <strong>"<?php echo htmlspecialchars($search_query); ?>"</strong>
                                    </h5>
                                </div>
                                <div class="col-md-4 text-md-end">
                                    <span class="badge" style="background-color: #F25C05; font-size: 0.9rem;">
                                        <?php echo $total_results; ?> result<?php echo $total_results != 1 ? 's' : ''; ?> found
                                    </span>
                                </div>
                            </div>
                        </div>

                        <?php if (!empty($results)): ?>
                            <!-- Search Results -->
                            <div class="search-results">
                                <?php foreach ($results as $result): ?>
                                    <div class="card search-result-item">
                                        <div class="card-body">
                                            <div class="d-flex justify-content-between align-items-start mb-3">
                                                <div>
                                                    <span class="result-type-badge badge
                                                        <?php
                                                        switch($result['type']) {
                                                            case 'blog': echo 'bg-primary'; break;
                                                            case 'store': echo 'bg-success'; break;
                                                            case 'portfolio': echo 'bg-warning text-dark'; break;
                                                            case 'faq': echo 'bg-info'; break;
                                                            case 'page': echo 'bg-secondary'; break;
                                                            default: echo 'bg-dark';
                                                        }
                                                        ?>">
                                                        <i class="fas
                                                            <?php
                                                            switch($result['type']) {
                                                                case 'blog': echo 'fa-blog'; break;
                                                                case 'store': echo 'fa-shopping-cart'; break;
                                                                case 'portfolio': echo 'fa-briefcase'; break;
                                                                case 'faq': echo 'fa-question-circle'; break;
                                                                case 'page': echo 'fa-file-alt'; break;
                                                                default: echo 'fa-file';
                                                            }
                                                            ?> me-1"></i>
                                                        <?php echo ucfirst($result['type']); ?>
                                                    </span>
                                                </div>
                                                <?php if (isset($result['category'])): ?>
                                                    <small class="text-muted" style="color: #F25C05 !important;">
                                                        <i class="fas fa-tag me-1"></i><?php echo $result['category']; ?>
                                                    </small>
                                                <?php endif; ?>
                                            </div>

                                            <h3 class="card-title" style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.2rem; line-height: 1.5;">
                                                <a href="<?php echo $result['url']; ?>" class="result-title">
                                                    <?php echo htmlspecialchars($result['title']); ?>
                                                </a>
                                            </h3>

                                            <p class="card-text result-description">
                                                <?php echo $result['description']; ?>
                                            </p>

                                            <div class="result-meta d-flex justify-content-between align-items-center mt-3">
                                                <div>
                                                    <i class="fas fa-link me-1" style="color: #F25C05;"></i>
                                                    <small class="text-muted"><?php echo $result['url']; ?></small>
                                                </div>
                                                <div>
                                                    <?php if (isset($result['date'])): ?>
                                                        <small class="text-muted">
                                                            <i class="fas fa-calendar me-1" style="color: #F25C05;"></i>
                                                            <?php echo date('M j, Y', strtotime($result['date'])); ?>
                                                        </small>
                                                    <?php endif; ?>
                                                    <?php if (isset($result['price'])): ?>
                                                        <small class="ms-3" style="color: #F25C05; font-weight: bold;">
                                                            <i class="fas fa-tag me-1"></i>₹<?php echo number_format($result['price']); ?>
                                                        </small>
                                                    <?php endif; ?>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                <?php endforeach; ?>
                            </div>

                    <!-- Pagination -->
                    <?php if (!empty($pagination)): ?>
                        <div class="d-flex justify-content-center mt-4">
                            <?php echo $pagination; ?>
                        </div>
                    <?php endif; ?>

                        <?php else: ?>
                            <!-- No Results -->
                            <div class="card shadow-sm">
                                <div class="card-body">
                                    <div class="no-results">
                                        <i class="fas fa-search"></i>
                                        <h3 style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif;">No results found</h3>
                                        <p class="text-muted mb-4">
                                            We couldn't find anything matching "<strong><?php echo htmlspecialchars($search_query); ?></strong>"
                                        </p>

                                        <div class="search-suggestions">
                                            <h6 style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif;">
                                                <i class="fas fa-lightbulb me-2" style="color: #F25C05;"></i>Search Tips:
                                            </h6>
                                            <ul class="list-unstyled mb-0">
                                                <li>• Try different keywords</li>
                                                <li>• Check your spelling</li>
                                                <li>• Use more general terms</li>
                                                <li>• Try searching for specific services like "web development" or "mobile app"</li>
                                            </ul>
                                        </div>

                                        <div class="mt-4">
                                            <h6 style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif;">Popular searches:</h6>
                                            <div class="d-flex flex-wrap justify-content-center gap-2 mt-2">
                                                <a href="<?php echo base_url('search?q=web+development'); ?>" class="btn btn-outline-primary btn-sm">Web Development</a>
                                                <a href="<?php echo base_url('search?q=mobile+app'); ?>" class="btn btn-outline-primary btn-sm">Mobile App</a>
                                                <a href="<?php echo base_url('search?q=portfolio'); ?>" class="btn btn-outline-primary btn-sm">Portfolio</a>
                                                <a href="<?php echo base_url('search?q=contact'); ?>" class="btn btn-outline-primary btn-sm">Contact</a>
                                                <a href="<?php echo base_url('search?q=services'); ?>" class="btn btn-outline-primary btn-sm">Services</a>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        <?php endif; ?>

                    <?php else: ?>
                        <!-- Empty Search -->
                        <div class="card shadow-sm">
                            <div class="card-body">
                                <div class="no-results">
                                    <i class="fas fa-search"></i>
                                    <h3 style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif;">Start your search</h3>
                                    <p class="text-muted">Enter a keyword to search across our website, blog, store, and more.</p>
                                </div>
                            </div>
                        </div>
                    <?php endif; ?>
                </div>
            </div>
        </div>
    </section>

    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>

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
        // Auto-focus search input and select text
        document.addEventListener('DOMContentLoaded', function() {
            const searchInput = document.querySelector('input[name="q"]');
            if (searchInput && searchInput.value) {
                searchInput.select();
            }
        });

        // Highlight search terms in results
        function highlightSearchTerms() {
            const searchQuery = '<?php echo addslashes($search_query); ?>';
            if (searchQuery) {
                const terms = searchQuery.toLowerCase().split(' ');
                const resultItems = document.querySelectorAll('.search-result-item');
                
                resultItems.forEach(item => {
                    const title = item.querySelector('.result-title');
                    const description = item.querySelector('.result-description');
                    
                    terms.forEach(term => {
                        if (term.length > 2) {
                            const regex = new RegExp(`(${term})`, 'gi');
                            if (title) {
                                title.innerHTML = title.innerHTML.replace(regex, '<mark>$1</mark>');
                            }
                            if (description) {
                                description.innerHTML = description.innerHTML.replace(regex, '<mark>$1</mark>');
                            }
                        }
                    });
                });
            }
        }

        // Call highlight function after page loads
        document.addEventListener('DOMContentLoaded', highlightSearchTerms);
    </script>
</body>
</html>
