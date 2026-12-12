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



    <!-- Our Services Section -->
    <section id="services" class="py-5">
        <div class="container">
            <h2 class="text-center mb-4"
                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5; padding: 10px;">
                Our Services
            </h2>
            <div class="row justify-content-center">
                <!-- Mobile App Development Section -->
                <div class="col-lg-8">
                    <div class="card mb-4 shadow-sm">
                        <div class="card-body">
                            <h3 class="card-title"
                                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5; padding: 10px;">
                                <span style="color: #F25C05;">1.</span> <i class="fas fa-mobile-alt"
                                    style="color: #F25C05;"></i> Mobile App Development
                            </h3>
                            <p class="card-text">
                                We specialize in building high-quality mobile applications tailored to meet your
                                business
                                needs. Whether it's for Android or iOS, we have you covered.
                            </p>

                            <!-- Platform Row -->
                            <div class="row mb-2">
                                <div class="col-6">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fab fa-android" style="color: #F25C05;"></i> Platform:
                                    </h4>
                                </div>
                                <div class="col-6">
                                    <p class="card-text">
                                        <i class="fab fa-apple" style="color: #F25C05;"></i> iOS
                                        <br><i class="fab fa-android" style="color: #F25C05;"></i> Android
                                    </p>
                                </div>
                            </div>

                            <!-- Development Row -->
                            <div class="row mb-2">
                                <div class="col-6">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-code" style="color: #F25C05;"></i> Development:
                                    </h4>
                                </div>
                                <div class="col-6">
                                    <p class="card-text">
                                        <i class="fab fa-react" style="color: #F25C05;"></i> React Native
                                        <br>
                                        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 448 512"
                                            style="width: 1em; height: 1em; vertical-align: middle; fill: #F25C05;">
                                            <path
                                                d="M429.5 236.3L291.7 374.1 429.5 512H272l-59.1-59.1-78.8-78.8L272 236.3H429.5zM272 0L16 256l78.8 78.8L429.5 0H272z" />
                                        </svg>
                                        Flutter
                                        <br>
                                        <svg fill="#F25C05" style="width: 1em; height: 1em; vertical-align: middle;"
                                            viewBox="0 0 24 24" role="img" xmlns="http://www.w3.org/2000/svg">
                                            <title>Android Studio icon</title>
                                            <path
                                                d="M12 0C6.0697 0 1.254 4.8158 1.254 10.746c0 3.29 1.4819 6.237 3.8144 8.209l4.5097-7.7987-.3926-.3907c-.115-.1151-.173-.2124-.1757-.3027a.2386.2386 0 010-.0293H9V7.875c0-.6155.5095-1.123 1.125-1.123h.6348V4.7383H13.25V6.752h.625c.6253 0 1.125.5075 1.1348 1.1328v2.539H15v.0098h-.002c-.0032.0868-.0511.1996-.1738.3223l-.0097.0097-.3907.3907 1.9336 3.3417c.8695-1.016 1.3965-2.3255 1.3965-3.752h2.004c0 2.1788-.9096 4.1538-2.3556 5.5606l1.5293 2.6504c2.333-1.9721 3.8145-4.9207 3.8145-8.211C22.7559 4.806 17.94 0 12 0zm6.9316 18.957a10.7911 10.7911 0 01-1.6523 1.1504l1.5195 2.627a.5687.5687 0 00.1973.205L20.5 23.9649c.0586.0391.127.0391.1855.0098.0587-.039.088-.0976.088-.166l-.1563-1.8066c-.0098-.0977-.039-.1856-.0879-.2735l-1.5977-2.7715zm-1.6523 1.1504l-1.498-2.5898a7.6932 7.6932 0 01-3.7715.9863 7.6932 7.6932 0 01-3.7715-.9863l-1.5 2.5976c1.556.8767 3.3504 1.379 5.2617 1.379 1.9182 0 3.7195-.5042 5.2793-1.3868zm-10.541.0078a10.788 10.788 0 01-1.67-1.1601l-1.5976 2.7636c-.0488.088-.0781.1758-.0879.2735l-.1367 1.8164c-.0098.0684.0293.127.0879.166.0586.039.127.0293.1855-.0098l1.504-1.0156c.0781-.0586.1464-.1269.1952-.205l1.5196-2.629zM12 7.7285v.0195c-.8288 0-1.4915.6622-1.4941 1.5.0026.8283.675 1.498 1.4941 1.498h.0098c.819-.0097 1.4914-.6699 1.4941-1.498-.0026-.8281-.675-1.4902-1.4941-1.5L12 7.7285zm-.9473 4.9043l-1.8183 3.1465A5.7067 5.7067 0 0012 16.4922c1.0063 0 1.9547-.2537 2.7559-.7031l-1.8145-3.1504-.375.375c-.1465.1563-.3515.2343-.5566.2343h-.0196c-.1954 0-.4003-.078-.5566-.2343l-.3809-.3809Z" />
                                        </svg> Android Studio
                                        <br>
                                    </p>
                                </div>
                            </div>

                            <!-- App Categories Row -->
                            <div class="row mb-2">
                                <div class="col-12">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-th-list" style="color: #F25C05;"></i> App Categories:
                                    </h4>
                                </div>
                            </div>
                            <div class="row">
                                <!-- First Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-gamepad" style="color: #F25C05;"></i> Entertainment
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-book" style="color: #F25C05;"></i> Education
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Second Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-heartbeat" style="color: #F25C05;"></i> Health & Fitness
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-home" style="color: #F25C05;"></i> Lifestyle
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Third Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-medkit" style="color: #F25C05;"></i> Medical
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-newspaper" style="color: #F25C05;"></i> News
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Fourth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-gamepad" style="color: #F25C05;"></i> Gaming
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-shopping-cart" style="color: #F25C05;"></i> Shopping
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Fifth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-users" style="color: #F25C05;"></i> Social Networking
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-plane" style="color: #F25C05;"></i> Travel
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Sixth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-ellipsis-h" style="color: #F25C05;"></i> More...
                                    </p>
                                </div>
                            </div>

                        </div>
                    </div>
                </div>
            </div>

            <!-- Web App Development Section -->
            <div class="row justify-content-center mt-5">
                <div class="col-lg-8">
                    <div class="card mb-4 shadow-sm">
                        <div class="card-body">
                            <h3 class="card-title"
                                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5; padding: 10px;">
                                <span style="color: #F25C05;">2.</span> <i class="fas fa-laptop-code"
                                    style="color: #F25C05;"></i> Web App Development
                            </h3>
                            <p class="card-text">
                                We specialize in building high-quality web applications tailored to meet your business
                                needs.
                                Whether it's for enhancing your website or developing complex web solutions, we have you
                                covered.
                            </p>

                            <!-- Platform Row -->
                            <div class="row mb-2">
                                <div class="col-6">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-globe" style="color: #F25C05;"></i> Platform:
                                    </h4>
                                </div>
                                <div class="col-6">
                                    <p class="card-text">
                                        <i class="fas fa-globe" style="color: #F25C05;"></i> Web App
                                    </p>
                                </div>
                            </div>

                            <!-- Development Row -->
                            <div class="row mb-2">
                                <div class="col-6">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-code" style="color: #F25C05;"></i> Development:
                                    </h4>
                                </div>
                                <div class="col-6">
                                    <p class="card-text">
                                        <i class="fab fa-html5" style="color: #F25C05;"></i> HTML<br> <i
                                            class="fab fa-css3-alt" style="color: #F25C05;"></i> CSS <br><i
                                            class="fab fa-js" style="color: #F25C05;"></i> JavaScript
                                        <br>
                                        <i class="fab fa-react" style="color: #F25C05;"></i> React <br><i
                                            class="fab fa-angular" style="color: #F25C05;"></i> Angular
                                        <br>
                                        <i class="fab fa-bootstrap" style="color: #F25C05;"></i> Bootstrap <br><i
                                            class="fas fa-database" style="color: #F25C05;"></i> MySQL
                                        <br>
                                        <i class="fab fa-python" style="color: #F25C05;"></i> Python
                                        <br>
                                        <i class="fab fa-node-js" style="color: #F25C05;"></i> Node.js
                                        <br>
                                        <i class="fab fa-java" style="color: #F25C05;"></i> Java
                                        <br>
                                        <i class="fab fa-laravel" style="color: #F25C05;"></i> Laravel
                                        <br>
                                        <i class="fab fa-php" style="color: #F25C05;"></i> PHP <i class="fas fa-cogs"
                                            style="color: #F25C05;"></i> Etc.
                                    </p>
                                </div>
                            </div>

                            <!-- Web App Categories Row -->
                            <div class="row mb-2">
                                <div class="col-12">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-th-list" style="color: #F25C05;"></i> Web App Categories:
                                    </h4>
                                </div>
                            </div>
                            <div class="row">
                                <!-- First Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-shopping-cart" style="color: #F25C05;"></i> E-commerce
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-blog" style="color: #F25C05;"></i> Blogging
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Second Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-users" style="color: #F25C05;"></i> Social Networks
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-calendar-alt" style="color: #F25C05;"></i> Scheduling Apps
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Third Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-file-alt" style="color: #F25C05;"></i> Document Control
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-podcast" style="color: #F25C05;"></i> Media Streaming
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Fourth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-chalkboard-teacher" style="color: #F25C05;"></i> Learning
                                        Management
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-briefcase" style="color: #F25C05;"></i> Project Management
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Fifth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-clipboard-list" style="color: #F25C05;"></i> Task Management
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-user-cog" style="color: #F25C05;"></i> CRM Systems
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Sixth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-ellipsis-h" style="color: #F25C05;"></i> More...
                                    </p>
                                </div>
                            </div>

                        </div>
                    </div>
                </div>
            </div>

            <!-- Desktop App Development Section -->
            <div class="row justify-content-center mt-5">
                <div class="col-lg-8">
                    <div class="card mb-4 shadow-sm">
                        <div class="card-body">
                            <h3 class="card-title"
                                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5; padding: 10px;">
                                <span style="color: #F25C05;">3.</span> <i class="fas fa-desktop"
                                    style="color: #F25C05;"></i> Desktop App Development
                            </h3>
                            <p class="card-text">
                                We provide comprehensive desktop application development services for a range of
                                platforms.
                                Whether you're targeting Windows, macOS, or Linux, we offer solutions that meet your
                                needs.
                            </p>

                            <!-- Platform Row -->
                            <div class="row mb-2">
                                <div class="col-6">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-laptop" style="color: #F25C05;"></i> Platform:
                                    </h4>
                                </div>
                                <div class="col-6">
                                    <p class="card-text">
                                        <i class="fab fa-windows" style="color: #F25C05;"></i> Windows<br>
                                        <i class="fab fa-apple" style="color: #F25C05;"></i> macOS<br>
                                        <i class="fas fa-tv" style="color: #F25C05;"></i> Apple TV<br>
                                        <i class="fab fa-linux" style="color: #F25C05;"></i> Linux<br>
                                        <i class="fab fa-freebsd" style="color: #F25C05;"></i> FreeBSD<br>
                                        <i class="fab fa-raspberry-pi" style="color: #F25C05;"></i> Raspberry Pi
                                    </p>
                                </div>
                            </div>

                            <!-- Development Row -->
                            <div class="row mb-2">
                                <div class="col-6">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-code" style="color: #F25C05;"></i> Development:
                                    </h4>
                                </div>
                                <div class="col-6">
                                    <p class="card-text">
                                        <i class="fab fa-java" style="color: #F25C05;"></i> Java Spring<br>
                                        <i class="fas fa-code" style="color: #F25C05;"></i> C++<br>
                                        <i class="fas fa-code-branch" style="color: #F25C05;"></i> C#<br>
                                        <i class="fab fa-python" style="color: #F25C05;"></i> Python<br>
                                        <i class="fas fa-laptop-code" style="color: #F25C05;"></i> Swift<br>
                                        <i class="fab fa-rust" style="color: #F25C05;"></i> Rust<br>
                                        <i class="fab fa-react" style="color: #F25C05;"></i> React<br>
                                        <i class="fas fa-cogs" style="color: #F25C05;"></i> Etc.
                                    </p>
                                </div>
                            </div>

                            <!-- Desktop App Categories Row -->
                            <div class="row mb-2">
                                <div class="col-12">
                                    <h4 class="card-subtitle"
                                        style="color: var(--secondary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                                        <i class="fas fa-th-list" style="color: #F25C05;"></i> Desktop App Categories:
                                    </h4>
                                </div>
                            </div>
                            <div class="row">
                                <!-- First Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-user-cog" style="color: #F25C05;"></i> System Utilities
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-edit" style="color: #F25C05;"></i> Text Editors
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Second Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-camera" style="color: #F25C05;"></i> Photo Editing
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-film" style="color: #F25C05;"></i> Video Editing
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Third Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-music" style="color: #F25C05;"></i> Music Production
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-gamepad" style="color: #F25C05;"></i> Gaming
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Fourth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-file-archive" style="color: #F25C05;"></i> File Compression
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-lock" style="color: #F25C05;"></i> Security Tools
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Fifth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-calendar-check" style="color: #F25C05;"></i> Productivity Tools
                                    </p>
                                </div>
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-desktop" style="color: #F25C05;"></i> Custom Solutions
                                    </p>
                                </div>
                            </div>
                            <div class="row">
                                <!-- Sixth Row of Categories -->
                                <div class="col-6 col-sm-6 col-md-4">
                                    <p class="card-text">
                                        <i class="fas fa-ellipsis-h" style="color: #F25C05;"></i> More...
                                    </p>
                                </div>
                            </div>

                        </div>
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