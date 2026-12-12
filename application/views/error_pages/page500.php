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
        /* General Body Styling */
        body {
            margin: 0;
            padding: 0;
            font-family: 'Poppins', sans-serif;
            background-color: #f4f6f9;
            color: #333;
        }

        /* Main Error Container */
        .error-container {
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            height: 60vh;
            text-align: center;
            padding: 10px;
        }

        /* Error Number Styling */
        .error-container h1 {
            font-size: 7rem;
            font-weight: 700;
            margin: 0;
            color: #F25C05;
        }

        /* Error Text Styling */
        .error-container h2 {
            font-size: 2rem;
            font-weight: 600;
            margin: 10px 0;
            color: #333;
        }

        /* Additional Information Text */
        .error-container p {
            font-size: 1.1rem;
            margin-bottom: 30px;
            line-height: 1.6;
            color: #6c757d;
        }

        /* Button Styling */
        .error-container .btn {
            color: #fff;
        }

        /* Hover Effect for Button */
        .error-container .btn:hover {
            background-color: #e04e02;
        }

        /* Responsive Design */
        @media (max-width: 768px) {
            .error-container h1 {
                font-size: 5rem;
            }

            .error-container h2 {
                font-size: 1.5rem;
            }

            .error-container p {
                font-size: 1rem;
            }

            .error-container .btn {
                font-size: 0.9rem;
                padding: 10px 25px;
            }
        }
    </style>


</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- Internal server error 500 -->
    <div class="error-container">
        <h1>500</h1>
        <h2>Internal Server Error</h2>
        <p>We're sorry, something went wrong on our server. Please try refreshing the page or come back later. If the issue persists, contact support.</p>
        <a href="<?php echo base_url(); ?>" class="btn button">
            <i class="fas fa-home"></i> Go Back to Home
        </a>
    </div>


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