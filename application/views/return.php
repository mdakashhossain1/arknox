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


    <!-- Bootstrap Terms and Conditions Section -->
    <section class="container my-5">
        <div class="row justify-content-center">
            <div class="col-lg-8 col-md-10">
                <div class="card shadow-sm">
                    <div class="card-body">
                        <h2 class="text-center mb-4"><?php echo $title; ?></h2>

                        <h1>Return Policy</h1>
                        <p>We offer a refund or exchange within the first <strong>7 days from the date of your
                                purchase</strong>. If 7 days have passed since your purchase, we cannot offer a return,
                            exchange, or refund of any kind. To qualify for a return or an exchange, the following
                            conditions must be met:</p>

                        <ul>
                            <li>The purchased item should be <strong>unused and in the same condition as you received
                                    it</strong>.</li>
                            <li>The item must be in its <strong>original packaging</strong>.</li>
                            <li>If the item was purchased during a sale, it <strong>may not be eligible for return or
                                    exchange</strong>.</li>
                        </ul>

                        <p>Only items that are found to be <strong>defective or damaged</strong> are eligible for
                            replacement through an exchange request.</p>

                        <h2>Non-Returnable Items</h2>
                        <p>Some product categories may be exempt from returns or refunds. These categories will be
                            clearly identified at the time of purchase.</p>

                        <h2>Return and Exchange Process</h2>
                        <p>For accepted return or exchange requests, once we receive and inspect the returned item, we
                            will notify you by email regarding the receipt of the item. If approved after our quality
                            check, your return or exchange request will be processed in accordance with our policies.
                        </p>

                    </div>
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
</body>

</html>