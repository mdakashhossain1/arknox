<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title><?php echo isset($title) ? $title : 'Arknox | Testimonials'; ?></title>
    <?php $this->view('headtop'); ?>

    <!-- load the head code -->
    <?php
    if (!empty($head_code)) {
        echo $head_code;
    }
    ?>

    <!-- load the json schema tag code -->
    <?php
    if (!empty($json_code)) {
        echo $json_code;
    }
    ?>

    <!-- Additional CSS for modal behavior -->
    <style>
        /* Hide sticky bar when modal is open */
        body.modal-open .sticky-bar {
            opacity: 0 !important;
            visibility: hidden !important;
            transform: translateY(100%) !important;
            pointer-events: none !important;
            display: none !important;
        }

        /* Ensure modal appears above all other elements */
        .modal {
            z-index: 9999;
        }

        /* Improve video modal appearance */
        #videoModal .modal-content {
            border-radius: 10px;
            overflow: hidden;
        }

        #videoModal .modal-header {
            border-bottom: 1px solid rgba(0,0,0,0.1);
        }

        /* Make sure video fills the modal properly */
        #testimonialVideo {
            display: block;
        }
    </style>
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- Testimonials Section -->
    <section class="py-5" style="margin-top: 20px;">
        <div class="container">
            <div class="row justify-content-center">
                <div class="col-lg-10">
                    <h2 class="text-center mb-4"
                        style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                        Over 1000+ People Trust Us
                    </h2>
                    <p class="text-center mb-5">
                        Hear what our clients have to say about their experience working with us.
                        These testimonials reflect our commitment to quality and customer satisfaction.
                    </p>

                    <!-- Testimonials Carousel -->
                    <div class="card shadow-sm mb-5">
                        <div class="card-body p-4">
                            <div class="owl-carousel video-slider position-relative">
                                <?php foreach ($video_testimonials as $testimonial): ?>
                                    <div class="video-slide text-center">
                                        <div class="video-box position-relative">
                                            <img src="<?= $testimonial->thumbnail_url ?>" alt="Video Thumbnail" class="img-fluid rounded" loading="lazy">
                                            <a href="#" class="play-btn position-absolute top-50 start-50 translate-middle"
                                                data-bs-toggle="modal" data-bs-target="#videoModal"
                                                data-video="<?= $testimonial->video_url ?>">
                                                <i class="fas fa-play-circle fa-3x" style="color: var(--primary-color);"></i>
                                            </a>
                                        </div>
                                        <p class="mt-3" style="font-weight: bold; font-family: 'Karla', sans-serif;">
                                            <?= strtoupper($testimonial->name) ?>
                                            <br>
                                            <small style="color: #666;"><?= $testimonial->role ?></small>
                                        </p>
                                    </div>
                                <?php endforeach; ?>
                            </div>
                        </div>
                    </div>

                    <div class="text-center mt-4">
                        <a href="#" class="button">
                            See All Reviews
                            <div class="icon">
                                <i class="fas fa-arrow-right"></i>
                            </div>
                        </a>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- Video Modal -->
    <div class="modal fade" id="videoModal" tabindex="-1" aria-labelledby="videoModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg modal-dialog-centered">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title" style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif;">
                        Video Testimonial
                    </h5>
                    <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
                </div>
                <div class="modal-body p-0">
                    <!-- YouTube iframe to embed videos -->
                    <iframe id="testimonialVideo" width="100%" height="450" frameborder="0" allow="autoplay; encrypted-media" allowfullscreen></iframe>
                </div>
            </div>
        </div>
    </div>

    <!-- Load footer -->
    <?php $this->load->view('footer'); ?>

    <!-- load the footer code -->
    <?php
    if (!empty($footer_code)) {
        echo $footer_code;
    }
    ?>

    <!-- Include jQuery (required for Owl Carousel and Bootstrap JS) -->
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <!-- Include Bootstrap JS -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <!-- Include Owl Carousel JS -->
    <script src="<?php echo base_url('assets/js/owl.carousel.min.js'); ?>"></script>

    <!-- Initialize Owl Carousel -->
    <script>
        $(document).ready(function(){
            $('.owl-carousel').owlCarousel({
                loop: true,
                margin: 20,
                nav: true,
                dots: true,
                autoplay: true,
                autoplayTimeout: 5000,
                responsive:{
                    0:{
                        items:1
                    },
                    600:{
                        items:2
                    },
                    1000:{
                        items:3
                    }
                }
            });

            // Handle video modal
            $('#videoModal').on('show.bs.modal', function (event) {
                var button = $(event.relatedTarget); // Button that triggered the modal
                var videoUrl = button.data('video'); // Get video URL
                var embedUrl = videoUrl.replace("watch?v=", "embed/"); // Convert YouTube link to embed link
                $('#testimonialVideo').attr('src', embedUrl);

                // Hide the sticky bar when modal is open
                $('body').addClass('modal-open');
                $('.sticky-bar').css({
                    'opacity': '0',
                    'visibility': 'hidden',
                    'transform': 'translateY(100%)',
                    'pointer-events': 'none',
                    'display': 'none'
                });
            });

            // Clear the iframe src when modal is closed to stop the video
            $('#videoModal').on('hidden.bs.modal', function () {
                $('#testimonialVideo').attr('src', '');

                // Show the sticky bar when modal is closed
                $('body').removeClass('modal-open');
                $('.sticky-bar').css({
                    'opacity': '1',
                    'visibility': 'visible',
                    'transform': 'translateY(0)',
                    'pointer-events': 'auto',
                    'display': 'block'
                });
            });
        });
    </script>
</body>
</html>
