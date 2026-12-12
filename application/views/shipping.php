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
                        <h1>Shipping Policy</h1>
    <p>At ARKnox, we are committed to providing efficient and timely delivery of our products and services. This Shipping Policy outlines our practices and policies regarding the shipping of orders placed on our platform, including domestic and international deliveries, expected delivery timelines, shipping costs, and other relevant details.</p>

    <h2>1. Shipping Methods and Carriers</h2>
    <p>We partner with trusted, registered domestic courier companies and/or Speed Post to ensure that your orders reach you in a timely manner. Our chosen shipping providers have a track record of secure and reliable deliveries, which helps us maintain the highest standards of service for our customers.</p>
    <ul>
        <li><strong>Domestic Shipping:</strong> Orders are generally shipped through established courier companies or Speed Post, depending on the location and feasibility.</li>
        <li><strong>International Shipping:</strong> We are continuously working on expanding our reach and services. For the most up-to-date information on international shipping options and destinations, please refer to our website or contact our support team.</li>
    </ul>

    <h2>2. Processing Time</h2>
    <p>Orders are processed within <strong>7 days</strong> from the date of the order and/or payment confirmation. In some cases, processing time may be adjusted based on the agreed delivery date at the time of order confirmation. During peak times or sales, processing times may vary slightly, and we will inform customers if any delays are anticipated.</p>

    <h2>3. Expected Delivery Times</h2>
    <p>Our goal is to deliver orders as quickly as possible while ensuring that items arrive in excellent condition. Delivery times vary depending on factors like the location of the delivery address and shipping method selected.</p>
    <ul>
        <li><strong>Standard Domestic Shipping:</strong> Orders typically arrive within 7–10 business days.</li>
        <li><strong>Expedited Shipping:</strong> For locations that support expedited shipping, orders can arrive within 3–5 business days. Additional costs may apply.</li>
        <li><strong>International Shipping:</strong> Delivery time for international orders can range from 15 to 30 days, depending on the destination and customs processing.</li>
    </ul>

    <h2>4. Shipping Costs and Fees</h2>
    <p>Shipping fees are calculated based on the destination, weight, dimensions, and shipping method. Shipping costs are visible at checkout and are non-refundable, even in cases where the order is returned or exchanged, unless there is a specific error on our part.</p>

    <h2>5. Shipping Restrictions</h2>
    <p>Some products or destinations may have specific shipping restrictions. If you place an order to a restricted location, we will inform you within 24–48 hours, and the order may be subject to cancellation if an alternative arrangement cannot be made.</p>

    <h2>6. Delivery and Order Tracking</h2>
    <p>Once your order has shipped, you will receive a tracking number by email. You may also log into your account on our platform to view tracking details. Please ensure someone is available to receive the package, or contact the courier for alternate arrangements if needed.</p>

    <h2>7. Delivery Address Accuracy</h2>
    <p>To ensure accurate and prompt delivery, please confirm that the address provided at the time of purchase is correct. ARKnox is not responsible for delays due to incorrect addresses.</p>

    <h2>8. Loss or Damage During Shipping</h2>
    <p>If an order arrives damaged or is not delivered, please contact our customer service team within 7 days. Provide photos or documentation of any damages. We may offer a replacement or refund based on the circumstances.</p>

    <h2>9. International Customs and Duties</h2>
    <p>Customs duties, taxes, or fees for international orders are the responsibility of the recipient. Any customs or import duties are payable upon delivery, and ARKnox is not responsible for delays caused by customs inspections.</p>

    <h2>10. Shipping Delays and COVID-19 Impact</h2>
    <p>Shipping delays may occasionally occur due to unforeseen circumstances such as weather conditions or global events like the COVID-19 pandemic. We will update you if your order is affected by external conditions impacting the delivery network.</p>

    <h2>11. Contact Information</h2>
    <p>For questions or further assistance regarding our Shipping Policy, please contact our customer support team:</p>
    <ul>
        <li><strong>Email:</strong> support@arknox.com</li>
        <li><strong>Phone:</strong> +918787388949</li>
        <li><strong>Hours of Operation:</strong> Monday to Friday, 9:00 AM - 6:00 PM (Local Time)</li>
    </ul>

    <p>Thank you for choosing ARKnox! We are committed to providing you with exceptional service and a seamless delivery experience.</p>
</body>

                    </div>
                </div>
            </div>
        </div>
    </section>


    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- jQuery (necessary for Owl Carousel) -->
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <!-- Bootstrap JS and dependencies -->
<!-- Bootstrap JS and dependencies -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/popper.min.js'); ?>"></script>

    <!-- main js -->
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>
</body>

</html>