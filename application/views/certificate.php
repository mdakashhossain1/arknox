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
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>


        <!-- certificate of arknox -->
        <section class="container py-5">
    <div class="card">
        <div class="row g-0">
            <div class="col-md-2 p-3">
                <img src="<?php echo base_url('assets/images/log.svg'); ?>" alt="Logo" class="img-fluid" style="width: 100px;">
            </div>
            <div class="col-md-10">
                <div class="card-body">
                    <h3 class="card-title fw-bold">Arknox is Enterprise Ready!</h3>
                    <p class="card-text">To ensure seamless operations, security, and compliance, Arknox is GST
                        Registered, MSME Certified, ISO Certified, and recognized by Startup India. We prioritize
                        transparency and efficiency in all our services, ensuring our clients are in safe hands.</p>

                    <div class="row">
                        <!-- GST Compliant -->
                        <div class="col-md-6">
                            <h5 class="fw-bold"><img src="<?php echo base_url('assets/images/gs.jpeg'); ?>" alt="GST Registered" class="img-fluid"
                                    style="width: 30px; margin-right: 10px;"> GST Registered</h5>
                            <p>At Arknox, we comply with Goods and Services Tax (GST) regulations, ensuring
                                transparency and accountability in all our business transactions. This ensures our
                                clients receive services that adhere to the highest industry standards.
                            <span><a href="#" data-bs-toggle="modal" data-bs-target="#gstModal" style='color: #F25C05;'>View Certificate</a></span></p>
                        </div>

                        <!-- MSME Certified -->
                        <div class="col-md-6">
                            <h5 class="fw-bold"><img src=" <?php echo base_url('assets/images/msm.jpeg'); ?>" alt="GST Registered" class="img-fluid"
                                    style="width: 30px; margin-right: 10px;"> MSME Certified</h5>
                            <p>We are proud to be recognized under the Micro, Small & Medium Enterprises (MSME)
                                category. This certification underscores our commitment to driving growth,
                                innovation, and providing quality services to all businesses.
                            <span><a href="#" data-bs-toggle="modal" data-bs-target="#msmeModal" style='color: #F25C05;'>View Certificate</a></span></p>
                        </div>

                        <!-- ISO Certified -->
                        <div class="col-md-6">
                            <h5 class="fw-bold"><img src=" <?php echo base_url('assets/images/is.jpeg'); ?>" alt="GST Registered" class="img-fluid"
                                    style="width: 30px; margin-right: 10px;"> ISO 9001:2015 Certified</h5>
                            <p>Our ISO 9001:2015 certification ensures that Arknox meets global standards for
                                information security management. We are committed to safeguarding your data and
                                maintaining the highest level of security across all processes.
                            <span><a href="#" data-bs-toggle="modal" data-bs-target="#isoModal" style='color: #F25C05;'>View Certificate</a></span></p>
                        </div>

                        <!-- Startup India Recognized -->
                        <div class="col-md-6">
                            <h5 class="fw-bold"><img src="<?php echo base_url('assets/images/startup-indi.jpeg'); ?>" alt="GST Registered"
                                    class="img-fluid" style="width: 30px; margin-right: 10px;"> Startup India
                                Recognized</h5>
                            <p>As a Startup India recognized company, Arknox is committed to driving innovation and
                                building cutting-edge solutions for businesses. Our certification validates our
                                entrepreneurial spirit and dedication to transforming ideas into reality.
                            <span><a href="#" data-bs-toggle="modal" data-bs-target="#startupModal" style='color: #F25C05;'>View Certificate</a></span></p>
                        </div>
                    </div>

                    <p class="card-text fw-bold">Your business is in safe hands with Arknox. Partner with us for
                        compliant, secure, and innovative solutions!</p>

                    <!-- Signature image -->
                    <div class="my-3">
                        <img src="<?php echo base_url('assets/images/signature.webp'); ?>" alt="Signature" class="img-fluid" style="width: 150px;">
                    </div>

                    <p class="card-text">Arknox<br>Akash Hossain<br>CEO, Arknox</p>
                </div>
            </div>
        </div>
    </div>
</section>

<!-- GST Modal -->
<div class="modal fade" id="gstModal" tabindex="-1" aria-labelledby="gstModalLabel" aria-hidden="true">
    <div class="modal-dialog modal-dialog-centered modal-xl">
        <div class="modal-content">
            <div class="modal-header">
                <h5 class="modal-title" id="gstModalLabel">GST Certificate</h5>
                <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
            </div>
            <div class="modal-body">
                <iframe src="<?php echo base_url('assets/certificates/rc_gst.pdf'); ?>" width="100%" height="600px" style="border: none;"></iframe>
            </div>
        </div>
    </div>
</div>

<!-- MSME Modal -->
<div class="modal fade" id="msmeModal" tabindex="-1" aria-labelledby="msmeModalLabel" aria-hidden="true">
    <div class="modal-dialog modal-dialog-centered modal-xl">
        <div class="modal-content">
            <div class="modal-header">
                <h5 class="modal-title" id="msmeModalLabel">MSME Certificate</h5>
                <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
            </div>
            <div class="modal-body">
                <iframe src="<?php echo base_url('assets/certificates/Print_Udyam_Registration_Certificate.pdf'); ?>" width="100%" height="600px" style="border: none;"></iframe>
            </div>
        </div>
    </div>
</div>

<!-- ISO Modal -->
<div class="modal fade" id="isoModal" tabindex="-1" aria-labelledby="isoModalLabel" aria-hidden="true">
    <div class="modal-dialog modal-dialog-centered modal-xl">
        <div class="modal-content">
            <div class="modal-header">
                <h5 class="modal-title" id="isoModalLabel">ISO 27001:2022 Certificate</h5>
                <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
            </div>
            <div class="modal-body">
                <iframe src="<?php echo base_url('assets/certificates/ARKNOX_QMS_iso.pdf'); ?>" width="100%" height="600px" style="border: none;"></iframe>
            </div>
        </div>
    </div>
</div>

<!-- Startup India Modal -->
<div class="modal fade" id="startupModal" tabindex="-1" aria-labelledby="startupModalLabel" aria-hidden="true">
    <div class="modal-dialog modal-dialog-centered modal-xl">
        <div class="modal-content">
            <div class="modal-header">
                <h5 class="modal-title" id="startupModalLabel">Startup India Certificate</h5>
                <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
            </div>
            <div class="modal-body">
                <iframe src="<?php echo base_url('assets/certificates/startup.pdf'); ?>" width="100%" height="600px" style="border: none;"></iframe>
            </div>
        </div>
    </div>
</div>

<script>
    // Disable right-click context menu on iframes
    document.addEventListener('contextmenu', function(e) {
        e.preventDefault();
    }, false);
</script>


    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- Google reCAPTCHA -->
    <script src="https://www.google.com/recaptcha/api.js" async defer></script>


    <script src="<?php echo base_url('assets/js/sweetalert.min.js'); ?>"></script>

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