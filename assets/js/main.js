
$(document).ready(function () {
    var $carousel = $('#imageCarousel');

    // Only initialize carousel if element exists
    if ($carousel.length > 0) {
        var carouselInstance = new bootstrap.Carousel($carousel[0], {
            interval: 3000,
            ride: 'carousel',
            touch: true,
            pause: false,
            wrap: true,
            keyboard: true
        });

        let touchStartX = 0;
        let touchEndX = 0;

        $carousel.on('touchstart', function (e) {
            touchStartX = e.originalEvent.changedTouches[0].screenX;
        });

        $carousel.on('touchend', function (e) {
            touchEndX = e.originalEvent.changedTouches[0].screenX;
            handleGesture();
        });

        function handleGesture() {
            if (touchEndX < touchStartX - 50) {
                carouselInstance.next();
            }
            if (touchEndX > touchStartX + 50) {
                carouselInstance.prev();
            }
        }
    }
});
$(document).ready(function () {
    $('#company_slider').owlCarousel({
        loop: true,              // Infinite loop
        margin: 10,              // Space between logos
        nav: false,              // No navigation buttons
        dots: false,             // No dots navigation
        autoplay: true,          // Auto-start the slider
        autoplayTimeout: 3000,   // Time between slides
        autoplayHoverPause: true,// Pause on hover
        smartSpeed: 600,         // Smooth transition speed
        responsive: {
            0: {
                items: 1         // 1 logo for small screens
            },
            600: {
                items: 3         // 3 logos for medium screens
            },
            1000: {
                items: 5         // 5 logos for large screens
            }
        }
    });
});

$(document).ready(function () {
    // Automatically open the first FAQ item on page load
    $('#collapseOne').addClass('show');
    $('#headingOne button').attr('aria-expanded', true);
    $('#headingOne i.icon_faq').removeClass('fa-plus').addClass('fa-minus'); // Set the icon to minus for the first FAQ

    // Toggle plus/minus icon on click
    $('.accordion .card-header button').on('click', function () {
        // Find the icon within the clicked button
        var icon = $(this).find('i.icon_faq');

        // Toggle the icon class between plus and minus
        if ($(this).attr('aria-expanded') === 'true') {
            icon.removeClass('fa-plus').addClass('fa-minus');
        } else {
            icon.removeClass('fa-minus').addClass('fa-plus');
        }

        // Reset icons for other collapsed elements
        $('.accordion .card-header button[aria-expanded="false"]').find('i.icon_faq').removeClass('fa-minus').addClass('fa-plus');
    });
});

$(document).ready(function () {
    // Hide sticky bar when any modal is shown
    $('.modal').on('show.bs.modal', function () {
        $('body').addClass('modal-open');
    });

    // Show sticky bar when any modal is hidden
    $('.modal').on('hidden.bs.modal', function () {
        if ($('.modal.show').length === 0) {
            $('body').removeClass('modal-open');
        }
    });
});

// Offer price animation removed - price is now set directly in HTML
// Counter animation removed - now using CountUp.js library in home.php

// $(document).ready(function () {
//     // Initialize Owl Carousel
//     $(".video-slider").owlCarousel({
//         loop: true,
//         margin: 10,
//         autoplay: true,
//         dots: true,
//         autoplayTimeout: 5000,
//         responsive: {
//             0: {
//                 items: 1
//             },
//             600: {
//                 items: 2
//             },
//             1000: {
//                 items: 3
//             }
//         }
//     });

//     // Handle video modal
//     $('#videoModal').on('show.bs.modal', function (event) {
//         var button = $(event.relatedTarget); // Button that triggered the modal
//         var videoSrc = button.data('video'); // Extract info from data-* attributes

//         // Update the video source
//         var modal = $(this);
//         modal.find('#modalVideo source').attr('src', videoSrc);
//         modal.find('#modalVideo')[0].load(); // Reload the video to reflect the new source
//     });

//     // Stop video when modal is closed
//     $('#videoModal').on('hide.bs.modal', function () {
//         var modalVideo = $(this).find('#modalVideo')[0];
//         modalVideo.pause(); // Pause the video when modal closes
//         modalVideo.currentTime = 0; // Reset video to the start
//     });
// });


