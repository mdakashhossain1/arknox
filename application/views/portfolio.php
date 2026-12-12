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
        .custom-tab {
            border: none;
            border-radius: 200px;
            padding: 10px 20px;
            margin: 0 5px;
            background-color: #f0f0f0;
            transition: background-color 0.3s ease, color 0.3s ease;
            box-shadow: 0 2px 5px rgba(0, 0, 0, 0.1);
        }

        .custom-tab.active {
            background-color: #F25C05;
            color: #f0f0f0;
            box-shadow: 0 4px 10px rgba(0, 0, 0, 0.2);
        }

        .custom-card {
            border-radius: 15px;
            box-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
            transition: transform 0.3s ease, box-shadow 0.3s ease;
        }

        .custom-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 8px 16px rgba(0, 0, 0, 0.2);
        }

        .custom-img {
            height: 200px;
            object-fit: contain;
            border-top-left-radius: 15px;
            border-top-right-radius: 15px;
            background-color: #f8f9fa;
        }

        /* Project Image Slider Styles */
        .project-slider {
            position: relative;
            overflow: hidden;
            border-top-left-radius: 15px;
            border-top-right-radius: 15px;
            height: 200px;
            background-color: #f8f9fa;
            display: flex;
            align-items: center;
            justify-content: center;
        }

        .slider-container {
            display: flex;
            transition: transform 0.5s ease;
            height: 100%;
        }

        .slider-item {
            flex: 0 0 100%;
            height: 100%;
        }

        .slider-item img {
            width: 100%;
            height: 100%;
            object-fit: contain;
            background-color: #f8f9fa;
            max-height: 100%;
            margin: 0 auto;
        }

        .slider-nav {
            position: absolute;
            top: 50%;
            width: 100%;
            display: flex;
            justify-content: space-between;
            transform: translateY(-50%);
            z-index: 10;
            padding: 0 10px;
        }

        .slider-nav button {
            background-color: rgba(255, 255, 255, 0.7);
            border: none;
            border-radius: 50%;
            width: 30px;
            height: 30px;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            transition: background-color 0.3s;
        }

        .slider-nav button:hover {
            background-color: rgba(255, 255, 255, 0.9);
        }

        .slider-dots {
            position: absolute;
            bottom: 10px;
            left: 0;
            right: 0;
            display: flex;
            justify-content: center;
            gap: 5px;
            z-index: 10;
        }

        .slider-dot {
            width: 8px;
            height: 8px;
            border-radius: 50%;
            background-color: rgba(255, 255, 255, 0.5);
            cursor: pointer;
            transition: background-color 0.3s;
        }

        .slider-dot.active {
            background-color: #F25C05;
        }

        /* Modal Slider Styles */
        .modal {
            z-index: 9999 !important; /* Ensure modal is above sticky bar */
        }

        .modal-backdrop {
            z-index: 9998 !important; /* Ensure backdrop is above sticky bar but below modal */
            background-color: rgba(0, 0, 0, 0.85) !important; /* Darker backdrop for better contrast */
        }

        body.modal-open .sticky-bar {
            display: none !important;
            opacity: 0 !important;
            visibility: hidden !important;
            pointer-events: none !important;
        }

        /* Modal Slider Styles */
        .modal-content {
            background-color: transparent !important;
            border: none !important;
            box-shadow: none !important;
        }

        .modal-header {
            border-bottom: none !important;
            padding: 0.5rem 1rem !important;
            position: absolute;
            right: 0;
            z-index: 20;
        }

        .btn-close {
            background-color: rgba(255, 255, 255, 0.7) !important;
            border-radius: 50% !important;
            padding: 0.5rem !important;
            opacity: 0.8 !important;
            transition: all 0.3s ease !important;
        }

        .btn-close:hover {
            background-color: rgba(255, 255, 255, 0.9) !important;
            opacity: 1 !important;
            transform: scale(1.1) !important;
        }

        .modal-slider-container {
            position: relative;
            padding-bottom: 30px; /* Reduce bottom space */
        }

        .modal-slider-nav {
            position: absolute;
            top: 50%;
            width: 100%;
            display: flex;
            justify-content: space-between;
            transform: translateY(-50%);
            z-index: 10;
        }

        .modal-slider-nav button {
            background-color: rgba(255, 255, 255, 0.7);
            border: none;
            border-radius: 50%;
            width: 45px;
            height: 45px;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            transition: all 0.3s ease;
            font-size: 1.2rem;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
            color: #F25C05;
            opacity: 0.8;
        }

        .modal-slider-nav button:hover {
            background-color: rgba(255, 255, 255, 0.9);
            transform: scale(1.1);
            box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
            opacity: 1;
        }

        .modal-slider-dots {
            position: absolute;
            bottom: 20px;
            left: 0;
            right: 0;
            display: flex;
            justify-content: center;
            gap: 12px;
            z-index: 10;
            padding: 10px 0;
        }

        .modal-slider-dot {
            width: 12px;
            height: 12px;
            border-radius: 50%;
            background-color: rgba(255, 255, 255, 0.7);
            cursor: pointer;
            transition: all 0.4s ease;
            position: relative;
            box-shadow: 0 0 5px rgba(0, 0, 0, 0.2);
            transform: scale(0.9);
        }

        .modal-slider-dot:hover {
            transform: scale(1.1);
            background-color: rgba(242, 92, 5, 0.7);
        }

        .modal-slider-dot.active {
            background-color: #F25C05;
            transform: scale(1.2);
            box-shadow: 0 0 8px rgba(242, 92, 5, 0.5);
        }

        /* Animation for dots */
        @keyframes pulse {
            0% { transform: scale(1); opacity: 1; }
            50% { transform: scale(1.2); opacity: 0.8; }
            100% { transform: scale(1); opacity: 1; }
        }

        .modal-slider-dot.active {
            animation: pulse 1.5s infinite ease-in-out;
        }
    </style>
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- tab layout -->
    <section class="container py-5">

        <!-- Trust Section -->
        <h2 class="text-center mb-4"
            style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
            Over 1000+ Successful Projects Delivered</h2>
        <p class="text-center mb-5">Explore some of our most outstanding projects completed in 2024. We are proud of the
            work we've done, and we believe you'll love it too.</p>

        <!-- Tabs Buttons -->
        <ul class="nav nav-pills justify-content-center mb-3" id="pills-tab" role="tablist">
            <li class="nav-item" role="presentation">
                <button class="active custom-tab" id="pills-web-tab" data-bs-toggle="pill" data-bs-target="#pills-web"
                    type="button" role="tab" aria-controls="pills-web" aria-selected="true"><i class="fas fa-globe"></i>
                    Web</button>
            </li>
            <li class="nav-item" role="presentation">
                <button class="custom-tab" id="pills-app-tab" data-bs-toggle="pill" data-bs-target="#pills-app"
                    type="button" role="tab" aria-controls="pills-app" aria-selected="false"><i
                        class="fab fa-android"></i> Application</button>
            </li>
        </ul>

        <!-- Tab Content -->
        <div class="tab-content" id="pills-tabContent">
            <!-- Web Projects Tab -->
            <div class="tab-pane fade show active" id="pills-web" role="tabpanel" aria-labelledby="pills-web-tab">
                <div class="row">
                    <?php if (!empty($web_projects)): ?>
                        <?php foreach ($web_projects as $index => $project): ?>
                            <div class="col-6 col-md-6 mb-4">
                                <div class="card custom-card">
                                    <?php if (!empty($project['images'])): ?>
                                        <div class="project-slider" data-project-id="<?php echo $project['id']; ?>">
                                            <div class="slider-container">
                                                <?php foreach ($project['images'] as $imgIndex => $image): ?>
                                                    <div class="slider-item">
                                                        <img src="<?php echo base_url('uploads/' . $image['image_name']); ?>"
                                                            loading="lazy" alt="<?php echo $project['title']; ?>"
                                                            data-image-index="<?php echo $imgIndex; ?>"
                                                            data-project-id="<?php echo $project['id']; ?>">
                                                    </div>
                                                <?php endforeach; ?>
                                            </div>

                                            <!-- Navigation Arrows -->
                                            <div class="slider-nav">
                                                <button class="slider-prev"><i class="fas fa-chevron-left"></i></button>
                                                <button class="slider-next"><i class="fas fa-chevron-right"></i></button>
                                            </div>

                                            <!-- Dots Indicator -->
                                            <div class="slider-dots">
                                                <?php foreach ($project['images'] as $imgIndex => $image): ?>
                                                    <div class="slider-dot <?php echo $imgIndex === 0 ? 'active' : ''; ?>"
                                                         data-index="<?php echo $imgIndex; ?>"></div>
                                                <?php endforeach; ?>
                                            </div>
                                        </div>
                                    <?php else: ?>
                                        <img src="<?php echo base_url('assets/images/no-image.jpg'); ?>"
                                            class="d-block w-100 custom-img" loading="lazy" alt="No Image Available">
                                    <?php endif; ?>

                                    <div class="card-body">
                                        <h5 class="card-title"><?php echo $project['title']; ?></h5>
                                        <p class="card-text"><?php echo $project['description']; ?></p>
                                        <?php if (!empty($project['project_url'])): ?>
                                            <a href="<?php echo $project['project_url']; ?>" target="_blank" class="btn btn-sm btn-primary">
                                                <i class="fas fa-external-link-alt"></i> View Project
                                            </a>
                                        <?php endif; ?>
                                    </div>
                                </div>
                            </div>
                        <?php endforeach; ?>
                    <?php else: ?>
                        <div class="col-12 text-center">
                            <p>No web projects found.</p>
                        </div>
                    <?php endif; ?>
                </div>
            </div>

            <!-- Application Projects Tab -->
            <div class="tab-pane fade" id="pills-app" role="tabpanel" aria-labelledby="pills-app-tab">
                <div class="row">
                    <?php if (!empty($app_projects)): ?>
                        <?php foreach ($app_projects as $index => $project): ?>
                            <div class="col-6 col-md-6 mb-4">
                                <div class="card custom-card">
                                    <?php if (!empty($project['images'])): ?>
                                        <div class="project-slider" data-project-id="<?php echo $project['id']; ?>">
                                            <div class="slider-container">
                                                <?php foreach ($project['images'] as $imgIndex => $image): ?>
                                                    <div class="slider-item">
                                                        <img src="<?php echo base_url('uploads/' . $image['image_name']); ?>"
                                                            loading="lazy" alt="<?php echo $project['title']; ?>"
                                                            data-image-index="<?php echo $imgIndex; ?>"
                                                            data-project-id="<?php echo $project['id']; ?>">
                                                    </div>
                                                <?php endforeach; ?>
                                            </div>

                                            <!-- Navigation Arrows -->
                                            <div class="slider-nav">
                                                <button class="slider-prev"><i class="fas fa-chevron-left"></i></button>
                                                <button class="slider-next"><i class="fas fa-chevron-right"></i></button>
                                            </div>

                                            <!-- Dots Indicator -->
                                            <div class="slider-dots">
                                                <?php foreach ($project['images'] as $imgIndex => $image): ?>
                                                    <div class="slider-dot <?php echo $imgIndex === 0 ? 'active' : ''; ?>"
                                                         data-index="<?php echo $imgIndex; ?>"></div>
                                                <?php endforeach; ?>
                                            </div>
                                        </div>
                                    <?php else: ?>
                                        <img src="<?php echo base_url('assets/images/no-image.jpg'); ?>"
                                            class="d-block w-100 custom-img" loading="lazy" alt="No Image Available">
                                    <?php endif; ?>

                                    <div class="card-body">
                                        <h5 class="card-title"><?php echo $project['title']; ?></h5>
                                        <p class="card-text"><?php echo $project['description']; ?></p>
                                        <?php if (!empty($project['project_url'])): ?>
                                            <a href="<?php echo $project['project_url']; ?>" target="_blank" class="btn btn-sm btn-primary">
                                                <i class="fas fa-external-link-alt"></i> View Project
                                            </a>
                                        <?php endif; ?>
                                    </div>
                                </div>
                            </div>
                        <?php endforeach; ?>
                    <?php else: ?>
                        <div class="col-12 text-center">
                            <p>No app projects found.</p>
                        </div>
                    <?php endif; ?>
                </div>
            </div>
        </div>
    </section>

    <!-- Image Modal for Popups -->
    <div class="modal fade" id="imageModal" tabindex="-1" aria-labelledby="imageModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-dialog-centered modal-xl">
            <div class="modal-content">
                <div class="modal-header border-0 p-2">
                    <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
                </div>
                <div class="modal-body p-0">
                    <div class="modal-slider-container">
                        <div id="modalSlider" class="carousel slide" data-bs-ride="carousel">
                            <div class="carousel-inner" id="modalCarouselInner">
                                <!-- Images will be loaded here dynamically -->
                            </div>

                            <!-- Navigation Arrows -->
                            <div class="modal-slider-nav">
                                <button class="modal-slider-prev" type="button" data-bs-target="#modalSlider" data-bs-slide="prev">
                                    <i class="fas fa-chevron-left"></i>
                                </button>
                                <button class="modal-slider-next" type="button" data-bs-target="#modalSlider" data-bs-slide="next">
                                    <i class="fas fa-chevron-right"></i>
                                </button>
                            </div>

                            <!-- Dots Indicator -->
                            <div class="modal-slider-dots" id="modalSliderDots">
                                <!-- Dots will be loaded here dynamically -->
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Load Footer -->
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

    <script>
        document.addEventListener('contextmenu', function (e) {
            e.preventDefault();
        }, false);
    </script>

    <script>
        $(document).ready(function () {
            // Initialize all project sliders
            initProjectSliders();

            // Handle modal close event to ensure sticky bar is shown again
            $('#imageModal').on('hidden.bs.modal', function () {
                // Make sure the modal-open class is removed
                $('body').removeClass('modal-open');
            });

            // Handle image click to show in modal
            $('.project-slider img').on('click', function (e) {
                e.stopPropagation(); // Prevent multiple clicks

                const projectId = $(this).data('project-id');
                const clickedIndex = $(this).data('image-index');

                // Find all images for this project
                const projectImages = [];
                $(`.project-slider[data-project-id="${projectId}"] img`).each(function() {
                    projectImages.push({
                        src: $(this).attr('src'),
                        alt: $(this).attr('alt')
                    });
                });

                // Clear existing carousel items
                $('#modalCarouselInner').empty();
                $('#modalSliderDots').empty();

                // Add all images to the carousel
                projectImages.forEach((image, index) => {
                    const isActive = index === clickedIndex ? 'active' : '';

                    // Add carousel item
                    $('#modalCarouselInner').append(`
                        <div class="carousel-item ${isActive}">
                            <div class="d-flex justify-content-center align-items-center" style="background-color: transparent;">
                                <img src="${image.src}" class="img-fluid" alt="${image.alt}"
                                     style="max-width: 100%; max-height: 85vh; object-fit: contain; display: block; margin: auto; border-radius: 8px; box-shadow: 0 5px 15px rgba(0,0,0,0.1);">
                            </div>
                        </div>
                    `);

                    // Add dot indicator
                    $('#modalSliderDots').append(`
                        <div class="modal-slider-dot ${isActive}" data-bs-target="#modalSlider" data-bs-slide-to="${index}"></div>
                    `);
                });

                // Show the modal
                const imageModal = new bootstrap.Modal(document.getElementById('imageModal'));
                imageModal.show();

                // Add modal-open class to body to hide sticky bar
                $('body').addClass('modal-open');

                // Initialize dot indicators functionality
                initModalDots();
            });

            // Function to initialize all project sliders
            function initProjectSliders() {
                $('.project-slider').each(function() {
                    const slider = $(this);
                    const container = slider.find('.slider-container');
                    const items = slider.find('.slider-item');
                    const totalItems = items.length;
                    let currentIndex = 0;

                    // Set initial position
                    updateSliderPosition();

                    // Handle next button click
                    slider.find('.slider-next').on('click', function(e) {
                        e.stopPropagation();
                        currentIndex = (currentIndex + 1) % totalItems;
                        updateSliderPosition();
                    });

                    // Handle previous button click
                    slider.find('.slider-prev').on('click', function(e) {
                        e.stopPropagation();
                        currentIndex = (currentIndex - 1 + totalItems) % totalItems;
                        updateSliderPosition();
                    });

                    // Handle dot click
                    slider.find('.slider-dot').on('click', function(e) {
                        e.stopPropagation();
                        currentIndex = $(this).data('index');
                        updateSliderPosition();
                    });

                    // Function to update slider position
                    function updateSliderPosition() {
                        container.css('transform', `translateX(-${currentIndex * 100}%)`);

                        // Update active dot
                        slider.find('.slider-dot').removeClass('active');
                        slider.find(`.slider-dot[data-index="${currentIndex}"]`).addClass('active');
                    }

                    // Auto-rotate slider every 8 seconds (slower rotation as requested)
                    setInterval(function() {
                        currentIndex = (currentIndex + 1) % totalItems;
                        updateSliderPosition();
                    }, 8000);
                });
            }

            // Function to initialize dot indicators
            function initModalDots() {
                // Handle modal dot indicators click
                $(document).off('click', '.modal-slider-dot').on('click', '.modal-slider-dot', function() {
                    const index = $(this).index();
                    $('#modalSlider').carousel(index);

                    // Update active dot
                    $('.modal-slider-dot').removeClass('active');
                    $(this).addClass('active');
                });

                // Update dots when carousel slides
                $('#modalSlider').off('slide.bs.carousel').on('slide.bs.carousel', function(e) {
                    const index = e.to;
                    $('.modal-slider-dot').removeClass('active');
                    $(`.modal-slider-dot:eq(${index})`).addClass('active');
                });
            }

            // Initialize dot indicators on page load
            initModalDots();

            // Remove modal-open class when modal is closed to show sticky bar again
            $('#imageModal').on('hidden.bs.modal', function () {
                if ($('.modal.show').length === 0) {
                    $('body').removeClass('modal-open');
                }
            });
        });
    </script>

    <script>
        <?php if (isset($error) && $error == true): ?>
            Swal.fire({
                icon: 'error',
                title: 'Validation Error',
                text: 'Please fill in all required fields correctly!',
                confirmButtonText: 'OK',
                confirmButtonColor: '#F25C05',  // Custom color for the button
                background: '#fefefe',  // Light background color
            });
        <?php endif; ?>
    </script>

</body>

</html>