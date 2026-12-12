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
        .contact-section {
            background-color: #f9f9f9;
            padding: 60px 0;
        }

        .contact-card {
            border: none;
            box-shadow: 0px 4px 8px rgba(0, 0, 0, 0.1);
            border-radius: 10px;
        }

        .contact-header {
            background-color: #ff5722;
            color: white;
            padding: 20px;
            text-align: center;
            border-top-left-radius: 10px;
            border-top-right-radius: 10px;
        }

        .contact-header img {
            width: 80px;
        }

        .form-control,
        .form-select {
            border-radius: 0.25rem;
        }

        .btn-primary {
            background-color: #ff5722;
            border: none;
            padding: 10px 20px;
        }

        .btn-primary:hover {
            background-color: #e64a19;
        }

        .contact-details i {
            font-size: 18px;
            color: #ff5722;
            margin-right: 10px;
        }

        .sticky-bar .button {
            background-color: #ff5722;
            color: white;
        }

        .icon-text {
            display: flex;
            align-items: center;
        }

        .icon-text i {
            margin-right: 10px;
        }

        .map-container {
            height: 100%;
            border-radius: 10px;
            overflow: hidden;
            box-shadow: 0px 4px 8px rgba(0, 0, 0, 0.1);
        }

        .map-container iframe {
            width: 100%;
            height: 100%;
            border: 0;
        }
    </style>
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- Contact Us Section -->
    <section class="contact-section">
        <div class="container">
            <div class="row justify-content-center">
                <!-- Contact Form Card -->
                <div class="col-md-8">
                    <div class="card contact-card">
                        <!-- Header with Logo and Background -->
                        <div class="contact-header">
                            <img src="<?php echo base_url('assets/images/log.svg'); ?>"
                                style="filter: brightness(0) invert(1);" alt="Site Logo">
                            <h2 class="mt-2">Contact Us</h2>
                        </div>
                        <!-- Contact Form Body -->
                        <div class="card-body">
                            <form id="contactForm" action="<?php echo base_url('contact/submit'); ?>" method="POST">
                                <div class="mb-3">
                                    <label for="name" style="color: #F25C05;" class="form-label icon-text"><i
                                            class="fas fa-user"></i>Name</label>
                                    <input type="text" class="form-control" id="name" name="name"
                                        placeholder="Your Name" required>
                                </div>
                                <div class="mb-3">
                                    <label for="email" style="color: #F25C05;" class="form-label icon-text"><i
                                            class="fas fa-envelope"></i>Email</label>
                                    <input type="email" class="form-control" id="email" name="email"
                                        placeholder="Your Email" required>
                                </div>
                                <div class="mb-3">
                                    <label for="phone" style="color: #F25C05;" class="form-label icon-text"><i
                                            class="fas fa-phone"></i>Phone</label>
                                    <input type="tel" class="form-control" id="phone" name="phone"
                                        placeholder="Your Phone Number" required>
                                </div>
                                <div class="mb-3">
                                    <label for="services" style="color: #F25C05;" class="form-label icon-text"><i
                                            class="fas fa-cogs"></i>Services</label>
                                    <select class="form-select" id="services" name="services" required>
                                        <option selected disabled>Choose a service</option>
                                        <option>App Development</option>
                                        <option>Web Development</option>
                                        <option>Source Code Purchase</option>
                                        <option>Consultation</option>
                                        <option>Other</option>
                                    </select>
                                </div>
                                <div class="mb-3">
                                    <label for="message" style="color: #F25C05;" class="form-label icon-text"><i
                                            class="fas fa-comment"></i>Message</label>
                                    <textarea class="form-control" id="message" name="message" rows="5"
                                        placeholder="Your Message" required></textarea>
                                </div>
                                <!-- Google reCAPTCHA -->
                                <!-- <div class="mb-3">
                                    <div class="g-recaptcha" data-sitekey="your-site-key"></div>
                                </div> -->
                                <div class="text-center">
                                    <button type="submit" class="btn btn-primary w-100">Submit <i
                                            class="fas fa-paper-plane"></i></button>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>
            </div>
            <!-- Contact Details and Google Map -->
            <div class="row mt-5">
                <div class="col-md-6 contact-details">
                    <h4>Office Address</h4>
                    <p><i class="fas fa-map-marker-alt"></i> Building No./Flat No.: KHATIYAN NO-2785
Road/Street: BLOCK TEPANIYA RD BLOCK
Nearby Landmark: NEAR PUMP HOUSE
Locality/Sub Locality: DHAJANAGAR GUAN, KHAMAR BARI
City/Town/Village: Udaipur
District: Gomati
State: Tripura
PIN Code: 799114</p>
                    <p><i class="fas fa-phone"></i> +91-8787388949</p>
                    <p><i class="fas fa-envelope"></i> support@arknox.in</p>
                </div>
                <div class="col-md-6">
                    <div class="map-container">
                        <iframe
                            src="https://www.google.com/maps/embed?pb=!1m14!1m8!1m3!1d3657.6125199240832!2d91.459766!3d23.546435!3m2!1i1024!2i768!4f13.1!3m3!1m2!1s0x3753990076f7f169%3A0x350ee1891c337f04!2sGoalgoan%20Khamar%20bari%20area!5e0!3m2!1sen!2sin!4v1728635873321!5m2!1sen!2sin"
                            width="600" height="450" style="border:0;" allowfullscreen="" loading="lazy"
                            referrerpolicy="no-referrer-when-downgrade"></iframe>
                    </div>
                </div>
            </div>
        </div>
    </section>


    <!-- arrange a call -->
    <section class="arrange-call-section py-5">
        <div class="container text-center">
            <div class="call-card p-4 mx-auto">
                <!-- Profile Image -->
                <img src="<?php echo base_url("uploads/profile_pictures/ceo-arknox.jpg"); ?>" alt="Consultation Image"
                    class="img-fluid mb-4 rounded-circle">
                <!-- Title -->
                <h2 class="fw-bold mb-3">Arrange a Call</h2>
                <!-- Description -->
                <p class="mb-3">Do you need an expert opinion or advice for your software development?</p>
                <p class="mb-4">If so, connect with us now for a free consultation call. Our solution architects and CTO
                    can nudge you towards success.</p>
                <!-- Call to Action Button -->
                <a href="tel:+918787388949" aria-label="Call +918787388949" class="btn btn-book-call btn-lg px-4 py-2">
                    <i class="fas fa-comment-alt"></i> BOOK A 30 MIN CALL
                </a>
            </div>
        </div>
    </section>


    <!-- ceo guarantee -->
    <section class="container py-5">
        <div class="card">
            <div class="row g-0">
                <div class="col-md-2 p-3">
                    <img src="<?php echo base_url('assets/images/moneyback-gurantee-new.webp'); ?>" alt="Logo"
                        class="img-fluid" style="width: 100px;">
                </div>
                <div class="col-md-10">
                    <div class="card-body">
                        <h3 class="card-title fw-bold">MY 100% NO-RISK DOUBLE-GUARANTEE</h3>
                        <p class="card-text">If you don’t like Arknox over the next 30 days, I will happily refund 100%
                            of your purchase. No questions asked.</p>
                        <p class="card-text">Here's why I'm offering this -</p>
                        <p class="card-text">At Arknox, we guarantee top-class solutions for your website and
                            application needs. Our team of skilled professionals is dedicated to understanding your
                            requirements and helping your business grow with the right tools and strategies.</p>
                        <p class="card-text">Take some time to explore how our solutions can make a real difference in
                            your business, and I’m confident you’ll love the results.</p>
                        <p class="card-text fw-bold">Thank you, and we look forward to being a part of your success!</p>

                        <!-- Signature image -->
                        <div class="my-3">
                            <img src="<?php echo base_url('assets/images/signature.webp'); ?>" alt="Signature"
                                class="img-fluid" style="width: 150px;">
                        </div>

                        <p class="card-text">Arknox<br>Akash Hossain<br>CEO, Arknox</p>
                    </div>
                </div>
            </div>
        </div>
    </section>


    <section class="container py-5">
        <div class="card">
            <div class="row g-0">
                <div class="col-md-2 p-3">
                    <img src="<?php echo base_url('assets/images/log.svg'); ?>" alt="Logo" class="img-fluid"
                        style="width: 100px;">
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
                                <h5 class="fw-bold"><img src="<?php echo base_url('assets/images/gs.jpeg'); ?>"
                                        alt="GST Registered" class="img-fluid" style="width: 30px; margin-right: 10px;">
                                    GST Registered</h5>
                                <p>At Arknox, we comply with Goods and Services Tax (GST) regulations, ensuring
                                    transparency and accountability in all our business transactions. This ensures our
                                    clients receive services that adhere to the highest industry standards.</p>
                            </div>

                            <!-- MSME Certified -->
                            <div class="col-md-6">
                                <h5 class="fw-bold"><img src=" <?php echo base_url('assets/images/msm.jpeg'); ?>"
                                        alt="GST Registered" class="img-fluid" style="width: 30px; margin-right: 10px;">
                                    MSME Certified</h5>
                                <p>We are proud to be recognized under the Micro, Small & Medium Enterprises (MSME)
                                    category. This certification underscores our commitment to driving growth,
                                    innovation, and providing quality services to all businesses.</p>
                            </div>

                            <!-- ISO Certified -->
                            <div class="col-md-6">
                                <h5 class="fw-bold"><img src=" <?php echo base_url('assets/images/is.jpeg'); ?>"
                                        alt="GST Registered" class="img-fluid" style="width: 30px; margin-right: 10px;">
                                    ISO 27001:2022 Certified</h5>
                                <p>Our ISO 27001:2022 certification ensures that Arknox meets global standards for
                                    information security management. We are committed to safeguarding your data and
                                    maintaining the highest level of security across all processes.</p>
                            </div>

                            <!-- Startup India Recognized -->
                            <div class="col-md-6">
                                <h5 class="fw-bold"><img
                                        src="<?php echo base_url('assets/images/startup-indi.jpeg'); ?>"
                                        alt="GST Registered" class="img-fluid" style="width: 30px; margin-right: 10px;">
                                    Startup India
                                    Recognized</h5>
                                <p>As a Startup India recognized company, Arknox is committed to driving innovation and
                                    building cutting-edge solutions for businesses. Our certification validates our
                                    entrepreneurial spirit and dedication to transforming ideas into reality.</p>
                            </div>
                        </div>

                        <p class="card-text fw-bold">Your business is in safe hands with Arknox. Partner with us for
                            compliant, secure, and innovative solutions!</p>

                        <!-- Signature image -->
                        <div class="my-3">
                            <img src="<?php echo base_url('assets/images/signature.webp'); ?>" alt="Signature"
                                class="img-fluid" style="width: 150px;">
                        </div>

                        <p class="card-text">Arknox<br>Akash Hossain<br>CEO, Arknox</p>
                    </div>
                </div>
            </div>
        </div>
    </section>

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