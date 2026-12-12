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

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>


    <!-- Bootstrap Terms and Conditions Section -->
    <section class="container my-5">
        <div class="row justify-content-center">
            <div class="col-lg-8 col-md-10">
                <div class="card shadow-sm">
                    <div class="card-body">
                        <h2 class="text-center mb-4"><?php echo $title; ?></h2>
                        <h1>Refund and Cancellation Policy</h1>
                        <p>This Refund and Cancellation Policy outlines the steps for canceling or seeking a refund for
                            a service purchased from ARKnox, including web and mobile app development services. Please
                            review the terms below:</p>

                        <h2>1. Service Cancellation Requests</h2>
                        <p><strong>Eligibility:</strong> Cancellations for services can only be considered if the
                            request is made within <strong>7 days of purchasing the service</strong> and before
                            substantial work on the project has commenced.</p>
                        <p><strong>Exceptions:</strong> Cancellations may not be accommodated if the project work has
                            already progressed significantly, including planning, development, or design stages. In such
                            cases, a partial refund may be considered based on the work completed.</p>

                        <h2>2. Non-Cancellable Services</h2>
                        <p><strong>Completed Services:</strong> ARKnox does not accept cancellation requests for
                            services that have been fully delivered or completed.</p>
                        <p><strong>Quality Assurance:</strong> Refunds may be issued if it is established that the
                            service provided does not meet the agreed-upon requirements or quality standards. Please
                            contact customer service if you are dissatisfied with the quality of the service.</p>

                        <h2>3. Project Discrepancies or Issues</h2>
                        <p><strong>Reporting:</strong> If the service does not match the project expectations as
                            specified in the initial agreement, please contact our customer service within <strong>7
                                days of delivery</strong>.</p>
                        <p><strong>Resolution:</strong> Our customer service team will review your concern and, if
                            appropriate, offer a revision or refund based on the findings.</p>

                        <h2>4. Refund Processing</h2>
                        <p><strong>Timeline:</strong> Approved refunds will be processed within <strong>7 days</strong>
                            of confirmation.</p>
                    </div>
                </div>
            </div>
        </div>
    </section>


    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>



    <!-- Bootstrap JS and dependencies -->
<!-- Bootstrap JS and dependencies -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/popper.min.js'); ?>"></script>

    <!-- main js -->
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>
    </body>

</html>