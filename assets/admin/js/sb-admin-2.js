(function($) {
  "use strict"; // Start of use strict

  // Smart sidebar state management with localStorage
  var sidebarStateKey = 'sidebarState';

  // Sync with instant inline script (runs in <head>)
  function syncSidebarState() {
    // Check if instant class was applied in head
    if (document.documentElement.className.indexOf('sidebar-toggled-instant') !== -1) {
      // Transfer instant state to body and sidebar
      $("body").addClass("sidebar-toggled");
      $(".sidebar").addClass("toggled");
      // Remove instant class from html
      document.documentElement.className = document.documentElement.className.replace('sidebar-toggled-instant', '').trim();
    }
  }

  // Save sidebar state to localStorage
  function saveSidebarState() {
    if ($(".sidebar").hasClass("toggled")) {
      localStorage.setItem(sidebarStateKey, 'toggled');
    } else {
      localStorage.setItem(sidebarStateKey, 'expanded');
    }
  }

  // Toggle the side navigation
  $("#sidebarToggle, #sidebarToggleTop").on('click', function(e) {
    $("body").toggleClass("sidebar-toggled");
    $(".sidebar").toggleClass("toggled");
    if ($(".sidebar").hasClass("toggled")) {
      $('.sidebar .collapse').collapse('hide');
    }
    // Save user preference
    saveSidebarState();
  });

  // Sync with inline instant script immediately
  syncSidebarState();

  // Close any open menu accordions when window is resized below 768px
  $(window).resize(function() {
    if ($(window).width() < 768) {
      $('.sidebar .collapse').collapse('hide');
    }

    // Auto-collapse sidebar on very small screens if not already toggled
    if ($(window).width() < 480 && !$(".sidebar").hasClass("toggled")) {
      $("body").addClass("sidebar-toggled");
      $(".sidebar").addClass("toggled");
      $('.sidebar .collapse').collapse('hide');
      saveSidebarState();
    }
  });

  // Prevent the content wrapper from scrolling when the fixed side navigation hovered over
  $('body.fixed-nav .sidebar').on('mousewheel DOMMouseScroll wheel', function(e) {
    if ($(window).width() > 768) {
      var e0 = e.originalEvent,
        delta = e0.wheelDelta || -e0.detail;
      this.scrollTop += (delta < 0 ? 1 : -1) * 30;
      e.preventDefault();
    }
  });

  // Scroll to top button appear
  $(document).on('scroll', function() {
    var scrollDistance = $(this).scrollTop();
    if (scrollDistance > 100) {
      $('.scroll-to-top').fadeIn();
    } else {
      $('.scroll-to-top').fadeOut();
    }
  });

  // Smooth scrolling using jQuery easing
  $(document).on('click', 'a.scroll-to-top', function(e) {
    var $anchor = $(this);
    $('html, body').stop().animate({
      scrollTop: ($($anchor.attr('href')).offset().top)
    }, 1000, 'easeInOutExpo');
    e.preventDefault();
  });

})(jQuery); // End of use strict
