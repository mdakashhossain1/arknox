<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Arknox -Android & Website Development</title>
    <?php $this->load->view('headtop'); ?>
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- Carousel (Image Slider) -->
    <div class="carousel-container">
        <div class="carousel-wrapper">
            <div id="imageCarousel" class="carousel slide" data-bs-ride="carousel" aria-live="polite">
                <!-- Indicators/Dots -->
                <div class="carousel-indicators">
                    <?php foreach ($images as $index => $image): ?>
                        <button type="button" data-bs-target="#imageCarousel" data-bs-slide-to="<?= $index; ?>"
                            class="<?= ($index == 0) ? 'active' : ''; ?>"
                            aria-current="<?= ($index == 0) ? 'true' : 'false'; ?>"
                            aria-label="Slide <?= $index + 1; ?>"></button>
                    <?php endforeach; ?>
                </div>

                <!-- Slides -->
                <div class="carousel-inner">
                    <?php foreach ($images as $index => $image): ?>
                        <div class="carousel-item <?= ($index == 0) ? 'active' : ''; ?>">
                            <?php if (!empty($image['image_url'])): ?>
                                <a href="<?= $image['image_url']; ?>" target="_blank">
                                    <img src="<?= base_url('uploads/' . $image['image_name']); ?>" class="d-block w-100"
                                        loading="lazy" alt="Slide <?= $index + 1; ?>" loading="lazy">
                                </a>
                            <?php else: ?>
                                <img src="<?= base_url('uploads/' . $image['image_name']); ?>" class="d-block w-100"
                                    loading="lazy" alt="Slide <?= $index + 1; ?>" loading="lazy">
                            <?php endif; ?>
                        </div>
                    <?php endforeach; ?>
                </div>
            </div>
        </div>
    </div>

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

    <!-- process we Follow -->
    <div class="process-section">
        <div class="process-header text-center">
            <h2 class="text-center mb-2"
                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                Process We Follow
            </h2>
            <p>ArKnox Technology welcomes you to embark on a smooth journey of concept to code. We follow a detailed
                software development process to ensure transparency and successful delivery of solutions.</p>
        </div>
        <div class="process-steps">
            <div class="step">
                <div class="step-icon" style="background-color: #f3e0e0;">
                    <span class="step-number">1</span>
                    <i class="fas fa-clipboard-list"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Requirement Analysis</p>
            </div>
            <div class="step">
                <div class="step-icon" style="background-color: #f7f3d0;">
                    <span class="step-number">2</span>
                    <i class="fas fa-tasks"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Project Planning</p>
            </div>
            <div class="step">
                <div class="step-icon" style="background-color: #e0f5e3;">
                    <span class="step-number">3</span>
                    <i class="fas fa-users"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Resource Allocation</p>
            </div>
            <div class="step">
                <div class="step-icon" style="background-color: #d8f3f0;">
                    <span class="step-number">4</span>
                    <i class="fas fa-code"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Sprint Wise Development</p>
            </div>
            <div class="step">
                <div class="step-icon" style="background-color: #e0e4f7;">
                    <span class="step-number">5</span>
                    <i class="fas fa-bug"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Testing & Bug Fixation</p>
            </div>
            <div class="step">
                <div class="step-icon" style="background-color: #e4d8f3;">
                    <span class="step-number">6</span>
                    <i class="fas fa-rocket"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Deployment & UAT</p>
            </div>
            <div class="step">
                <div class="step-icon" style="background-color: #f3d0d0;">
                    <span class="step-number">7</span>
                    <i class="fas fa-headset"></i>
                </div>
                <p class="card-text"
                    style="font-size: 13px; margin-top: 5px; font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;">
                    Support Managed & Assistance</p>
            </div>
        </div>
        <!-- Connect Now Button -->
        <div class="d-flex justify-content-center mt-4">
            <a class="button" href="tel:+918787388949" style="text-decoration: none;" aria-label="Call +918787388949">
                Let's Discuss Your Project
                <svg fill="currentColor" viewBox="0 0 24 24" class="icon">
                    <path clip-rule="evenodd"
                        d="M12 2.25c-5.385 0-9.75 4.365-9.75 9.75s4.365 9.75 9.75 9.75 9.75-4.365 9.75-9.75S17.385 2.25 12 2.25zm4.28 10.28a.75.75 0 000-1.06l-3-3a.75.75 0 10-1.06 1.06l1.72 1.72H8.25a.75.75 0 000 1.5h5.69l-1.72 1.72a.75.75 0 101.06 1.06l3-3z"
                        fill-rule="evenodd"></path>
                </svg>
            </a>
        </div>

    </div>

    <!-- Technologies Section -->
    <section id="technologies" class="py-5">
        <div class="container">
            <h2 class="text-center mb-4"
                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.5rem; line-height: 1.5;">
                Technologies We Use
            </h2>
            <div class="row text-center">
                <!-- Technology 1 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <div
                            style="display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center;">
                            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 448 512"
                                style="width: 1em; height: 1em; font-size: 2em; vertical-align: middle; fill: #F25C05;">
                                <path
                                    d="M429.5 236.3L291.7 374.1 429.5 512H272l-59.1-59.1-78.8-78.8L272 236.3H429.5zM272 0L16 256l78.8 78.8L429.5 0H272z" />
                            </svg>
                            <h5 class="mt-3">Flutter</h5>
                        </div>
                    </div>
                </div>
                <!-- Technology 2 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-java" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Java</h5>
                    </div>
                </div>
                <!-- Technology 3 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-wordpress" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">WordPress</h5>
                    </div>
                </div>
                <!-- Technology 4 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fas fa-brain" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Artificial Intelligence</h5>
                    </div>
                </div>
                <!-- Technology 5 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-swift" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Swift</h5>
                    </div>
                </div>
                <!-- Technology 6 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fas fa-code" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">HTML</h5>
                    </div>
                </div>
                <!-- Technology 7 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fas fa-train" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Ruby on Rails</h5>
                    </div>
                </div>
                <!-- Technology 8 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-react" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">React</h5>
                    </div>
                </div>
                <!-- Technology 9 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-js-square" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">JavaScript</h5>
                    </div>
                </div>
                <!-- Technology 10 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-node-js" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Node.js</h5>
                    </div>
                </div>
                <!-- Technology 11 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-php" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">PHP</h5>
                    </div>
                </div>
                <!-- Technology 12 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-python" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Python</h5>
                    </div>
                </div>
                <!-- Technology 13 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-angular" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Angular</h5>
                    </div>
                </div>
                <!-- Technology 14 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-laravel" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Laravel</h5>
                    </div>
                </div>
                <!-- Technology 15 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-docker" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Docker</h5>
                    </div>
                </div>
                <!-- Technology 16 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-aws" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">AWS</h5>
                    </div>
                </div>
                <!-- Technology 17 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-vuejs" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Vue.js</h5>
                    </div>
                </div>
                <!-- Technology 18 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-git" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Git</h5>
                    </div>
                </div>
                <!-- Technology 19 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <i class="fab fa-rust" style="font-size: 2em; color: #F25C05;"></i>
                        <h5 class="mt-3">Rust</h5>
                    </div>
                </div>
                <!-- Technology 20 -->
                <div class="col-lg-3 col-md-4 col-6 mb-4">
                    <div class="card border-0 shadow-sm p-4">
                        <div
                            style="display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center;">
                            <svg style="width: 1em; height: 1em; font-size: 2em; fill: #F25C05;" viewBox="0 0 24 24"
                                role="img" xmlns="http://www.w3.org/2000/svg">
                                <path
                                    d="M0 24V13.848L13.505 0H24L0 24zM0 0v12.672L12.05 0H0zm1.335 24H24L12.699 12.618 1.335 24z" />
                            </svg>
                            <h5 class="mt-3">Kotlin</h5>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Connect Now Button -->
            <div class="d-flex justify-content-center mt-4">
                <a class="button" href="tel:+918787388949" style="text-decoration: none;"
                    aria-label="Call +918787388949">
                    Connect Now
                    <svg fill="currentColor" viewBox="0 0 24 24" class="icon">
                        <path clip-rule="evenodd"
                            d="M12 2.25c-5.385 0-9.75 4.365-9.75 9.75s4.365 9.75 9.75 9.75 9.75-4.365 9.75-9.75S17.385 2.25 12 2.25zm4.28 10.28a.75.75 0 000-1.06l-3-3a.75.75 0 10-1.06 1.06l1.72 1.72H8.25a.75.75 0 000 1.5h5.69l-1.72 1.72a.75.75 0 101.06 1.06l3-3z"
                            fill-rule="evenodd"></path>
                    </svg>
                </a>
            </div>



        </div>
    </section>

    <!-- Trusted Section start -->
    <section class="row_am trusted_section">
        <!-- container start -->
        <div class="container">
            <div class="section_title" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="100">
                <!-- h2 -->
                <h2 class="text-center mb-2"
                    style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                    We Are Registered & Certified By</h2>
                <!-- p -->
                <!--<p></p>-->
            </div>

            <!-- logos slider start -->
            <div class="company_logos">
                <div id="company_slider" class="owl-carousel owl-theme">
                    <div class="item">
                        <div class="logo">
                            <img src="<?php echo base_url() ?>assets/images/startup-indi.jpeg" loading="lazy"
                                alt="image">
                        </div>
                    </div>
                    <div class="item">
                        <div class="logo">
                            <img src="<?php echo base_url() ?>assets/images/msm.jpeg" loading="lazy" alt="image">
                        </div>
                    </div>
                    <div class="item">
                        <div class="logo">
                            <img src="<?php echo base_url() ?>assets/images/gs.jpeg" loading="lazy" alt="image">
                        </div>
                    </div>
                    <div class="item">
                        <div class="logo">
                            <img src="<?php echo base_url() ?>assets/images/g2.jpeg" loading="lazy" alt="image">
                        </div>
                    </div>
                    <div class="item">
                        <div class="logo">
                            <img src="<?php echo base_url() ?>assets/images/is.jpeg" loading="lazy" alt="image">
                        </div>
                    </div>
                </div>
            </div>
            <!-- logos slider end -->
        </div>
        <!-- container end -->
    </section>
    <!-- Trusted Section ends -->

    <!-- our Achievements -->
    <section id="stats" class="stats-section py-5">
        <div class="container text-center">
            <!-- Heading and Subtext -->
            <h2 class="section-heading"
                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                Our Achievements</h2>
            <p class="section-description">Delivering excellence worldwide, and counting our success in every number.
            </p>

            <!-- Statistics Row -->
            <div class="row stats-container p-4">
                <!-- Years of Business -->
                <div class="col-md-3 col-6 stats-item">
                    <i class="fas fa-briefcase fa-3x icon-color mb-2"></i>
                    <div class="count" data-count="3">0</div>
                    <p class="text">Years of Business</p>
                </div>

                <!-- Projects Delivered -->
                <div class="col-md-3 col-6 stats-item">
                    <i class="fas fa-tasks fa-3x icon-color mb-2"></i>
                    <div class="count" data-count="2989">0</div>
                    <p class="text">Projects Delivered</p>
                </div>

                <!-- Happy Customers -->
                <div class="col-md-3 col-6 stats-item">
                    <i class="fas fa-smile fa-3x icon-color mb-2"></i>
                    <div class="count" data-count="200">0</div>
                    <p class="text">Happy Customers</p>
                </div>

                <!-- Countries Served -->
                <div class="col-md-3 col-6 stats-item">
                    <i class="fas fa-globe fa-3x icon-color mb-2"></i>
                    <div class="count" data-count="40">0</div>
                    <p class="text">Countries Served</p>
                </div>
            </div>
        </div>
    </section>
    <!-- our Achievements end -->

    <!-- We Guarantee You Section -->
    <section id="guarantee-section" class="container guarantee-section">
        <h2
            style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
            We Guarantee You</h2>
        <ul class="guarantee-list">
            <li><i class="fas fa-check-circle"></i> We ensure to provide highly robust, secure, user-friendly, and
                scalable products no matter how complex your project is.</li>
            <li><i class="fas fa-check-circle"></i> We offer a 15-day risk-free trial (No payment required) so you only
                have to pay if you are satisfied with the developer.</li>
            <li><i class="fas fa-check-circle"></i> We assure to provide the highest quality product at the most
                effective price.</li>
            <li><i class="fas fa-check-circle"></i> We believe in transparency and integrity at a top-notch level and
                guarantee on-time delivery of your application.</li>
            <li><i class="fas fa-check-circle"></i> We assure you that we will connect, create, collaborate, and stay
                committed to your growth.</li>
            <li><i class="fas fa-check-circle"></i> We guarantee absolute ownership of your project & ensure 100% safety
                and security of your information.</li>
        </ul>
    </section>


    <!-- arrange a call -->
    <section class="arrange-call-section py-5">
        <div class="container text-center">
            <div class="call-card p-4 mx-auto">
                <!-- Profile Image -->
                <img src="<?php echo base_url("uploads/profile_pictures/ceo-arknox.jpg"); ?>" loading="lazy"
                    alt="Consultation Image" class="img-fluid mb-4 rounded-circle">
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
                    <img src="<?php echo base_url('assets/images/moneyback-gurantee-new.webp'); ?>" loading="lazy"
                        alt="Logo" class="img-fluid" style="width: 100px;">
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
                            <img src="<?php echo base_url('assets/images/signature.webp'); ?>" loading="lazy"
                                alt="Signature" class="img-fluid" style="width: 150px;">
                        </div>

                        <p class="card-text">Arknox<br>
                        <a href="<?php echo base_url('ceo'); ?>" class="text-decoration-none fw-bold" style="color: #ff5722;">Akash Hossain</a><br>
                        CEO, Arknox</p>

                        <!-- Learn more about CEO button -->
                        <div class="mt-3">
                            <a href="<?php echo base_url('ceo'); ?>" class="btn btn-outline-primary btn-sm">
                                <i class="fas fa-user-tie me-1"></i>Learn More About Our CEO
                            </a>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- certificate of arknox -->
    <section class="container py-5">
        <div class="card">
            <div class="row g-0">
                <div class="col-md-2 p-3">
                    <img src="<?php echo base_url('assets/images/log.svg'); ?>" loading="lazy" alt="Logo"
                        class="img-fluid" style="width: 100px;">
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
                                        loading="lazy" alt="GST Registered" class="img-fluid"
                                        style="width: 30px; margin-right: 10px;">
                                    GST Registered</h5>
                                <p>At Arknox, we comply with Goods and Services Tax (GST) regulations, ensuring
                                    transparency and accountability in all our business transactions. This ensures our
                                    clients receive services that adhere to the highest industry standards.
                                    <span><a href="#" data-bs-toggle="modal" data-bs-target="#gstModal"
                                            style='color: #F25C05;'>View Certificate</a></span>
                                </p>
                            </div>

                            <!-- MSME Certified -->
                            <div class="col-md-6">
                                <h5 class="fw-bold"><img src=" <?php echo base_url('assets/images/msm.jpeg'); ?>"
                                        loading="lazy" alt="GST Registered" class="img-fluid"
                                        style="width: 30px; margin-right: 10px;">
                                    MSME Certified</h5>
                                <p>We are proud to be recognized under the Micro, Small & Medium Enterprises (MSME)
                                    category. This certification underscores our commitment to driving growth,
                                    innovation, and providing quality services to all businesses.
                                    <span><a href="#" data-bs-toggle="modal" data-bs-target="#msmeModal"
                                            style='color: #F25C05;'>View Certificate</a></span>
                                </p>
                            </div>

                            <!-- ISO Certified -->
                            <div class="col-md-6">
                                <h5 class="fw-bold"><img src=" <?php echo base_url('assets/images/is.jpeg'); ?>"
                                        loading="lazy" alt="GST Registered" class="img-fluid"
                                        style="width: 30px; margin-right: 10px;">
                                    ISO 9001:2015 Certified</h5>
                                <p>Our ISO 9001:2015 certification ensures that Arknox meets global standards for
                                    information security management. We are committed to safeguarding your data and
                                    maintaining the highest level of security across all processes.
                                    <span><a href="#" data-bs-toggle="modal" data-bs-target="#isoModal"
                                            style='color: #F25C05;'>View Certificate</a></span>
                                </p>
                            </div>

                            <!-- Startup India Recognized -->
                            <div class="col-md-6">
                                <h5 class="fw-bold"><img
                                        src="<?php echo base_url('assets/images/startup-indi.jpeg'); ?>" loading="lazy"
                                        alt="GST Registered" class="img-fluid" style="width: 30px; margin-right: 10px;">
                                    Startup India
                                    Recognized</h5>
                                <p>As a Startup India recognized company, Arknox is committed to driving innovation and
                                    building cutting-edge solutions for businesses. Our certification validates our
                                    entrepreneurial spirit and dedication to transforming ideas into reality.
                                    <span><a href="#" data-bs-toggle="modal" data-bs-target="#startupModal"
                                            style='color: #F25C05;'>View Certificate</a></span>
                                </p>
                            </div>
                        </div>

                        <p class="card-text fw-bold">Your business is in safe hands with Arknox. Partner with us for
                            compliant, secure, and innovative solutions!</p>

                        <!-- Signature image -->
                        <div class="my-3">
                            <img src="<?php echo base_url('assets/images/signature.webp'); ?>" loading="lazy"
                                alt="Signature" class="img-fluid" style="width: 150px;">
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
                    <div class="text-center p-4" id="gstLoader">
                        <div class="spinner-border text-primary" role="status">
                            <span class="visually-hidden">Loading...</span>
                        </div>
                        <p class="mt-2">Loading certificate...</p>
                    </div>
                    <iframe id="gstIframe" width="100%" height="600px" style="border: none; display: none;"></iframe>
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
                    <div class="text-center p-4" id="msmeLoader">
                        <div class="spinner-border text-primary" role="status">
                            <span class="visually-hidden">Loading...</span>
                        </div>
                        <p class="mt-2">Loading certificate...</p>
                    </div>
                    <iframe id="msmeIframe" width="100%" height="600px" style="border: none; display: none;"></iframe>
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
                    <div class="text-center p-4" id="isoLoader">
                        <div class="spinner-border text-primary" role="status">
                            <span class="visually-hidden">Loading...</span>
                        </div>
                        <p class="mt-2">Loading certificate...</p>
                    </div>
                    <iframe id="isoIframe" width="100%" height="600px" style="border: none; display: none;"></iframe>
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
                    <div class="text-center p-4" id="startupLoader">
                        <div class="spinner-border text-primary" role="status">
                            <span class="visually-hidden">Loading...</span>
                        </div>
                        <p class="mt-2">Loading certificate...</p>
                    </div>
                    <iframe id="startupIframe" width="100%" height="600px"
                        style="border: none; display: none;"></iframe>
                </div>
            </div>
        </div>
    </div>

    <!-- tab layout -->
    <style>
        .custom-tab {
            border: none;
            border-radius: 200px;
            padding: 10px 20px;
            margin: 0 5px;
            background-color: #f0f0f0;
            transition: background-color 0.3s ease, color 0.3s ease;
            box-shadow: 0 2px 5px rgba(0, 0, 0, 0.1);
        }

        .custom-tab.active {
            background-color: #F25C05;
            color: #f0f0f0;
            box-shadow: 0 4px 10px rgba(0, 0, 0, 0.2);
        }

        .custom-card {
            border-radius: 15px;
            box-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
            transition: transform 0.3s ease, box-shadow 0.3s ease;
        }

        .custom-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 8px 16px rgba(0, 0, 0, 0.2);
        }

        .custom-img {
            height: 200px;
            object-fit: contain;
            border-top-left-radius: 15px;
            border-top-right-radius: 15px;
            background-color: #f8f9fa;
        }

        /* Project Image Slider Styles */
        .project-slider {
            position: relative;
            overflow: hidden;
            border-top-left-radius: 15px;
            border-top-right-radius: 15px;
            height: 200px;
            background-color: #f8f9fa;
            display: flex;
            align-items: center;
            justify-content: center;
        }

        .slider-container {
            display: flex;
            transition: transform 0.5s ease;
            height: 100%;
        }

        .slider-item {
            flex: 0 0 100%;
            height: 100%;
        }

        .slider-item img {
            width: 100%;
            height: 100%;
            object-fit: contain;
            background-color: #f8f9fa;
            max-height: 100%;
            margin: 0 auto;
        }

        .slider-nav {
            position: absolute;
            top: 50%;
            width: 100%;
            display: flex;
            justify-content: space-between;
            transform: translateY(-50%);
            z-index: 10;
            padding: 0 10px;
        }

        .slider-nav button {
            background-color: rgba(255, 255, 255, 0.7);
            border: none;
            border-radius: 50%;
            width: 30px;
            height: 30px;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            transition: background-color 0.3s;
        }

        .slider-nav button:hover {
            background-color: rgba(255, 255, 255, 0.9);
        }

        .slider-dots {
            position: absolute;
            bottom: 10px;
            left: 0;
            right: 0;
            display: flex;
            justify-content: center;
            gap: 5px;
            z-index: 10;
        }

        .slider-dot {
            width: 8px;
            height: 8px;
            border-radius: 50%;
            background-color: rgba(255, 255, 255, 0.5);
            cursor: pointer;
            transition: background-color 0.3s;
        }

        .slider-dot.active {
            background-color: #F25C05;
        }

        /* Modal Styles to hide sticky bar */
        .modal {
            z-index: 9999 !important;
            /* Ensure modal is above sticky bar */
        }

        .modal-backdrop {
            z-index: 9998 !important;
            /* Ensure backdrop is above sticky bar but below modal */
            background-color: rgba(0, 0, 0, 0.85) !important;
            /* Darker backdrop for better contrast */
        }

        body.modal-open .sticky-bar {
            display: none !important;
            opacity: 0 !important;
            visibility: hidden !important;
            pointer-events: none !important;
        }

        /* Typewriter effect styles */
        .cursor {
            animation: blink 1s infinite;
            color: #007bff;
            font-weight: bold;
        }

        @keyframes blink {
            0%, 50% { opacity: 1; }
            51%, 100% { opacity: 0; }
        }

        /* Smooth transitions for content changes */
        #offer-image, #offer-price, #original-price {
            transition: all 0.5s ease;
        }

        .sticky-bar {
            background: white;
            color: #333;
            border: 1px solid #e0e0e0;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
        }

        .sticky-bar .text-dark {
            color: #333 !important;
        }

        /* Modal Slider Styles */
        .modal-content {
            background-color: transparent !important;
            border: none !important;
            box-shadow: none !important;
        }

        .modal-header {
            border-bottom: none !important;
            padding: 0.5rem 1rem !important;
            position: absolute;
            right: 0;
            z-index: 20;
        }

        .btn-close {
            background-color: rgba(255, 255, 255, 0.7) !important;
            border-radius: 50% !important;
            padding: 0.5rem !important;
            opacity: 0.8 !important;
            transition: all 0.3s ease !important;
        }

        .btn-close:hover {
            background-color: rgba(255, 255, 255, 0.9) !important;
            opacity: 1 !important;
            transform: scale(1.1) !important;
        }

        .modal-slider-container {
            position: relative;
            padding-bottom: 30px;
            /* Reduce bottom space */
        }

        .modal-slider-nav {
            position: absolute;
            top: 50%;
            width: 100%;
            display: flex;
            justify-content: space-between;
            transform: translateY(-50%);
            z-index: 10;
            padding: 0 20px;
        }

        .modal-slider-nav button {
            background-color: rgba(255, 255, 255, 0.7);
            border: none;
            border-radius: 50%;
            width: 45px;
            height: 45px;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            transition: all 0.3s ease;
            font-size: 1.2rem;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
            color: #F25C05;
            opacity: 0.8;
        }

        .modal-slider-nav button:hover {
            background-color: rgba(255, 255, 255, 0.9);
            transform: scale(1.1);
            box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
            opacity: 1;
        }

        .modal-slider-dots {
            position: absolute;
            bottom: 20px;
            left: 0;
            right: 0;
            display: flex;
            justify-content: center;
            gap: 12px;
            z-index: 10;
            padding: 10px 0;
        }

        .modal-slider-dot {
            width: 12px;
            height: 12px;
            border-radius: 50%;
            background-color: rgba(255, 255, 255, 0.7);
            cursor: pointer;
            transition: all 0.4s ease;
            position: relative;
            box-shadow: 0 0 5px rgba(0, 0, 0, 0.2);
            transform: scale(0.9);
        }

        .modal-slider-dot:hover {
            transform: scale(1.1);
            background-color: rgba(242, 92, 5, 0.7);
        }

        .modal-slider-dot.active {
            background-color: #F25C05;
            transform: scale(1.2);
            box-shadow: 0 0 8px rgba(242, 92, 5, 0.5);
        }

        /* Animation for dots */
        @keyframes pulse {
            0% {
                transform: scale(1);
                opacity: 1;
            }

            50% {
                transform: scale(1.2);
                opacity: 0.8;
            }

            100% {
                transform: scale(1);
                opacity: 1;
            }
        }

        .modal-slider-dot.active {
            animation: pulse 1.5s infinite ease-in-out;
        }
    </style>

    <!-- tab layout -->
    <section class="container py-5" id="projects-section">

        <!-- Trust Section -->
        <h2 class="text-center mb-4"
            style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
            Over 1000+ Successful Projects Delivered</h2>
        <p class="text-center mb-5">Explore some of our most outstanding projects completed in 2024. We are proud of the
            work we've done, and we believe you'll love it too.</p>

        <!-- Tabs Buttons -->
        <ul class="nav nav-pills justify-content-center mb-3" id="pills-tab" role="tablist">
            <li class="nav-item" role="presentation">
                <button class="active custom-tab" id="pills-web-tab" data-bs-toggle="pill" data-bs-target="#pills-web"
                    type="button" role="tab" aria-controls="pills-web" aria-selected="true"><i class="fas fa-globe"></i>
                    Web</button>
            </li>
            <li class="nav-item" role="presentation">
                <button class="custom-tab" id="pills-app-tab" data-bs-toggle="pill" data-bs-target="#pills-app"
                    type="button" role="tab" aria-controls="pills-app" aria-selected="false"><i
                        class="fab fa-android"></i> Application</button>
            </li>
        </ul>

        <!-- Tab Content -->
        <div class="tab-content" id="pills-tabContent">
            <!-- Loading Placeholder -->
            <div id="projects-loading" class="text-center py-5">
                <div class="spinner-border text-primary" role="status">
                    <span class="visually-hidden">Loading...</span>
                </div>
                <p class="mt-2">Loading projects...</p>
            </div>

            <!-- Web Projects Tab -->
            <div class="tab-pane fade show active" id="pills-web" role="tabpanel" aria-labelledby="pills-web-tab">
                <div class="row" id="web-projects-container">
                    <!-- Web projects will be loaded here via AJAX -->
                </div>
            </div>

            <!-- Application Projects Tab -->
            <div class="tab-pane fade" id="pills-app" role="tabpanel" aria-labelledby="pills-app-tab">
                <div class="row" id="app-projects-container">
                    <!-- App projects will be loaded here via AJAX -->
                </div>
            </div>
        </div>
    </section>

    <!-- Image Modal for Popups -->
    <div class="modal fade" id="imageModal" tabindex="-1" aria-labelledby="imageModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-dialog-centered modal-xl">
            <div class="modal-content">
                <div class="modal-header border-0 p-2">
                    <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
                </div>
                <div class="modal-body p-0">
                    <div class="modal-slider-container position-relative">
                        <div id="modalSlider" class="carousel slide" data-bs-ride="carousel">
                            <div class="carousel-inner" id="modalCarouselInner">
                                <!-- Carousel item will be populated dynamically -->
                                <div class="carousel-item active">
                                    <div class="d-flex justify-content-center align-items-center"
                                        style="max-height: 90vh; overflow-y: auto; background-color: transparent;">
                                        <img id="modalImage" src="" class="img-fluid" loading="lazy" alt="Project Image"
                                            style="max-width: 100%; max-height: 85vh; object-fit: contain; display: block; margin: auto; border-radius: 8px; box-shadow: 0 5px 15px rgba(0,0,0,0.1);">
                                    </div>
                                </div>
                            </div>

                            <!-- Navigation Arrows -->
                            <div class="modal-slider-nav">
                                <button class="modal-slider-prev" type="button" data-bs-target="#modalSlider"
                                    data-bs-slide="prev">
                                    <i class="fas fa-chevron-left"></i>
                                </button>
                                <button class="modal-slider-next" type="button" data-bs-target="#modalSlider"
                                    data-bs-slide="next">
                                    <i class="fas fa-chevron-right"></i>
                                </button>
                            </div>

                            <!-- Dots Indicator -->
                            <div class="modal-slider-dots" id="modalSliderDots">
                                <!-- Dots will be populated dynamically -->
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </div>


    <!-- video testimunials -->
    <section class="video-slider-section py-5" id="video-testimonials-section">
        <div class="container">
            <h2 class="text-center mb-4"
                style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                Over 1000+ people trust us
            </h2>
            <p class="text-center mb-5">Cart gives you the blocks & components you need to create a truly professional
                website, landing page or admin panel for your SaaS.
            </p>

            <!-- Loading Placeholder for Video Testimonials -->
            <div id="video-testimonials-loading" class="text-center py-5" style="display: none;">
                <div class="spinner-border text-primary" role="status">
                    <span class="visually-hidden">Loading...</span>
                </div>
                <p class="mt-2">Loading video testimonials...</p>
            </div>

            <!-- Owl Carousel Container -->
            <div id="video-testimonials-container">
                <!-- Video testimonials will be loaded here via lazy loading -->
            </div>

            <div class="text-center mt-4">
                <a href="<?php echo base_url('testimonials') ?>" class="btn btn-outline-primary">See all reviews by our
                    customers</a>
            </div>
        </div>
    </section>

    <!-- Modal for video -->
    <div class="modal fade" id="videoModal" tabindex="-1" aria-labelledby="videoModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg modal-dialog-centered">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title">Video Testimonial</h5>
                    <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
                </div>
                <div class="modal-body">
                    <!-- YouTube iframe to embed videos -->
                    <iframe id="testimonialVideo" width="100%" height="400" frameborder="0"
                        allow="autoplay; encrypted-media" allowfullscreen></iframe>
                </div>
            </div>
        </div>
    </div>


    <!-- FAQ-Section start -->
    <section class="row_am faq_section mt-5 mb-5">
        <div class="container">
            <div class="section_title" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="300">
                <h2 class="text-center mb-2"
                    style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                    FAQ - Frequently Asked Questions
                </h2>
                <p>Welcome to our FAQ section! Here, you'll find answers to some of the most common questions we
                    receive.</p>
            </div>

            <div class="faq_panel">
                <div class="accordion" id="accordionExample">

                    <!-- Loop through FAQs dynamically -->
                    <?php if (!empty($faqs)): ?>
                        <?php foreach ($faqs as $index => $faq): ?>
                            <div class="card" data-aos="fade-up" data-aos-duration="1500">
                                <div class="card-header" id="heading<?php echo $index; ?>">
                                    <h2 class="mb-0">
                                        <button class="btn btn-link d-flex justify-content-between align-items-center w-100"
                                            type="button" data-bs-toggle="collapse"
                                            data-bs-target="#collapse<?php echo $index; ?>"
                                            aria-expanded="<?php echo $index === 0 ? 'true' : 'false'; ?>"
                                            aria-controls="collapse<?php echo $index; ?>">
                                            <?php echo $faq->question; ?>
                                            <i class="icon_faq fas fa-plus"></i>
                                        </button>
                                    </h2>
                                </div>
                                <div id="collapse<?php echo $index; ?>"
                                    class="collapse <?php echo $index === 0 ? 'show' : ''; ?>"
                                    aria-labelledby="heading<?php echo $index; ?>" data-bs-parent="#accordionExample">
                                    <div class="card-body">
                                        <p><?php echo $faq->answer; ?></p>
                                    </div>
                                </div>
                            </div>
                        <?php endforeach; ?>
                    <?php else: ?>
                        <p>No FAQs available at the moment.</p>
                    <?php endif; ?>

                </div>
            </div>
        </div>
    </section>
    <!-- FAQ-Section end -->


    <!-- Load navigation menu -->
    <?php $this->load->view('footer'); ?>

    <!-- sticky bar -->
    <div class="sticky-bar container-fluid">
    <!-- Close button -->
    <button class="sticky-bar-close" onclick="hideStickyBar()" style="position: absolute; top: 5px; right: 10px; background: none; border: none; color: #666; font-size: 18px; cursor: pointer; z-index: 10001; padding: 0; width: 25px; height: 25px; display: flex; align-items: center; justify-content: center;">
        <i class="fas fa-times"></i>
    </button>

    <div class="row flex-nowrap align-items-center justify-content-between text-center text-md-start">
        <!-- Column 1: Dynamic Image -->
        <div class="col-3 col-md-3">
            <img id="offer-image" src="<?php echo base_url('assets/images/contact-mi.jpeg'); ?>" alt="Offer Image" class="img-fluid"
                style="width: 100px; transition: all 0.5s ease;">
        </div>

        <!-- Column 2: Dynamic Text content with typewriter effect -->
        <div class="col-5 col-md-4">
            <h2 id="offer-title" class="mb-1 text-dark"
                style="font-weight: bold; font-family: 'Karla', sans-serif; font-size: 11px; line-height: 1.3; min-height: 32px; max-height: 32px; overflow: hidden; display: flex; align-items: center;">
                <span id="typewriter-title"></span><span class="cursor">|</span>
            </h2>
            <p id="offer-description" class="mb-1 text-dark"
                style="font-weight: 500; font-family: 'Karla', sans-serif; font-size: 9px; line-height: 1.2; min-height: 24px; max-height: 24px; overflow: hidden; display: flex; align-items: center;">
                <span id="typewriter-desc"></span>
            </p>
            <p class="text-muted" style="font-size: 8px; margin: 0;">*Limited Time Offer</p>
        </div>

        <!-- Column 3: Dynamic Price -->
        <div class="col-4 col-md-5 text-md-end">
            <div id="offer-price" class="offer-price text-dark">Rs 4,999/-</div>
            <div id="original-price" class="original-price text-danger"><s>Rs 10,998</s></div>
        </div>
    </div>

    <!-- Full-width Button in New Row for Mobile -->
    <div class="row mt-2">
        <div class="col-12">
            <a href="tel:+918787388949" style="text-decoration:none">
            <button class="button w-100">
                <span id="button-text"><i class="fas fa-graduation-cap"></i> ₹4,999 /- Get School Software</span> <i class="fa fa-phone"></i>
            </button>
            </a>
        </div>
    </div>

    </div>
    <!-- sticky bar end -->


    <!-- jQuery (necessary for Owl Carousel) -->
     <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <!-- Owl Carousel JS -->
    <script src="<?php echo base_url('assets/js/owl.carousel.min.js'); ?>"></script>
    <!-- Bootstrap JS and dependencies -->
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/popper.min.js'); ?>"></script>
    <!-- main js -->
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>

    <script>
        // Disable right-click context menu on iframes
        document.addEventListener('contextmenu', function (e) {
            e.preventDefault();
        }, false);
    </script>

    <script>
        // Software offers data - trending and popular software categories
        const softwareOffers = [
            {
                category: "School Management",
                title: "School Management Pro",
                description: "Complete School Solution",
                price: "₹4,999/-",
                originalPrice: "₹12,999",
                buttonText: "₹4,999 /- Get School Software",
                image: "https://cdn-icons-png.flaticon.com/128/3048/3048425.png",
                icon: "fas fa-graduation-cap"
            },
            {
                category: "E-commerce Website",
                title: "E-commerce Store Builder",
                description: "Online Shopping Platform",
                price: "₹8,999/-",
                originalPrice: "₹25,999",
                buttonText: "₹8,999 /- Create Online Store",
                image: "https://cdn-icons-png.flaticon.com/128/3081/3081559.png",
                icon: "fas fa-shopping-cart"
            },
            {
                category: "Restaurant Management",
                title: "Restaurant POS System",
                description: "Food & Order Management",
                price: "₹6,999/-",
                originalPrice: "₹18,999",
                buttonText: "₹6,999 /- Get Restaurant App",
                image: "https://cdn-icons-png.flaticon.com/128/3075/3075977.png",
                icon: "fas fa-utensils"
            },
            {
                category: "Hospital Management",
                title: "Hospital Management Pro",
                description: "Healthcare Solution",
                price: "₹9,999/-",
                originalPrice: "₹29,999",
                buttonText: "₹9,999 /- Get Hospital Software",
                image: "https://cdn-icons-png.flaticon.com/128/2382/2382533.png",
                icon: "fas fa-hospital"
            },
            {
                category: "Inventory Management",
                title: "Stock Management Pro",
                description: "Inventory Control System",
                price: "₹4,999/-",
                originalPrice: "₹14,999",
                buttonText: "₹4,999 /- Get Inventory App",
                image: "https://cdn-icons-png.flaticon.com/128/10951/10951881.png",
                icon: "fas fa-boxes"
            },
            {
                category: "Real Estate CRM",
                title: "Property Management Pro",
                description: "Real Estate Solution",
                price: "₹7,999/-",
                originalPrice: "₹22,999",
                buttonText: "₹7,999 /- Get Property App",
                image: "https://cdn-icons-png.flaticon.com/128/1907/1907649.png",
                icon: "fas fa-home"
            },
            {
                category: "Gym Management",
                title: "Fitness Center Pro",
                description: "Gym & Member Management",
                price: "₹5,999/-",
                originalPrice: "₹16,999",
                buttonText: "₹5,999 /- Get Gym Software",
                image: "https://cdn-icons-png.flaticon.com/128/2936/2936886.png",
                icon: "fas fa-dumbbell"
            },
            {
                category: "Salon & Spa",
                title: "Beauty Salon Manager",
                description: "Appointment & Booking",
                price: "₹4,999/-",
                originalPrice: "₹13,999",
                buttonText: "₹4,999 /- Get Salon App",
                image: "https://cdn-icons-png.flaticon.com/128/1940/1940993.png",
                icon: "fas fa-cut"
            },
            {
                category: "Accounting Software",
                title: "Accounting Pro Suite",
                description: "GST & Billing Solution",
                price: "₹3,999/-",
                originalPrice: "₹11,999",
                buttonText: "₹3,999 /- Get Accounting App",
                image: "https://cdn-icons-png.flaticon.com/128/2830/2830284.png",
                icon: "fas fa-calculator"
            },
            {
                category: "Taxi Booking App",
                title: "Ride Booking Platform",
                description: "Uber-like Taxi App",
                price: "₹12,999/-",
                originalPrice: "₹39,999",
                buttonText: "₹12,999 /- Create Taxi App",
                image: "https://cdn-icons-png.flaticon.com/128/2401/2401174.png",
                icon: "fas fa-taxi"
            },
            {
                category: "Food Delivery App",
                title: "Food Delivery Platform",
                description: "Swiggy-like Food App",
                price: "₹14,999/-",
                originalPrice: "₹44,999",
                buttonText: "₹14,999 /- Create Food App",
                image: "https://cdn-icons-png.flaticon.com/128/9561/9561688.png",
                icon: "fas fa-motorcycle"
            },
            {
                category: "Learning Management",
                title: "Online Learning Platform",
                description: "E-learning Solution",
                price: "₹8,999/-",
                originalPrice: "₹26,999",
                buttonText: "₹8,999 /- Create Learning App",
                image: "https://cdn-icons-png.flaticon.com/128/13799/13799157.png",
                icon: "fas fa-book-open"
            }
        ];

        let currentOfferIndex = 0;
        let typewriterTimeout;

        // Typewriter effect function
        function typeWriter(element, text, speed = 100) {
            element.innerHTML = '';
            let i = 0;

            function type() {
                if (i < text.length) {
                    element.innerHTML += text.charAt(i);
                    i++;
                    typewriterTimeout = setTimeout(type, speed);
                }
            }
            type();
        }

        // Function to change offer content
        function changeOfferContent() {
            const offer = softwareOffers[currentOfferIndex];

            // Clear any existing typewriter timeout
            if (typewriterTimeout) {
                clearTimeout(typewriterTimeout);
            }

            // Update image with smooth transition
            const imageElement = document.getElementById('offer-image');
            imageElement.style.opacity = '0.3';
            setTimeout(() => {
                imageElement.src = offer.image;
                imageElement.alt = offer.category + ' Icon';
                imageElement.style.opacity = '1';
            }, 200);

            // Update content with typewriter effect
            typeWriter(document.getElementById('typewriter-title'), offer.title, 80);

            setTimeout(() => {
                typeWriter(document.getElementById('typewriter-desc'), offer.description, 60);
            }, offer.title.length * 80 + 200);

            // Update price and button with icon
            document.getElementById('offer-price').textContent = offer.price;
            document.getElementById('original-price').innerHTML = `<s>${offer.originalPrice}</s>`;
            document.getElementById('button-text').innerHTML = `<i class="${offer.icon}"></i> ${offer.buttonText}`;

            // Move to next offer
            currentOfferIndex = (currentOfferIndex + 1) % softwareOffers.length;
        }

        // Function to hide sticky bar
        function hideStickyBar() {
            $('.sticky-bar').fadeOut(300);
            // Don't store in localStorage so it shows again on refresh
        }

        $(document).ready(function () {
            // Always show sticky bar on page load (don't check localStorage)
            $('.sticky-bar').show();

            // Start the offer rotation
            changeOfferContent();
            setInterval(changeOfferContent, 5000); // Change every 5 seconds

            // Handle modal close events to ensure sticky bar is shown again
            $('.modal').on('hidden.bs.modal', function () {
                // Make sure the modal-open class is removed
                $('body').removeClass('modal-open');
            });

            // Handle modal show events to ensure sticky bar is hidden
            $('.modal').on('show.bs.modal', function () {
                // Add modal-open class to body to hide sticky bar
                $('body').addClass('modal-open');
            });

            // Handle image click to show in modal
            $('img').on('click', function () {
                // Skip if this is inside a modal or has a parent with data-bs-toggle attribute
                if ($(this).closest('.modal').length > 0 || $(this).closest('[data-bs-toggle]').length > 0) {
                    return;
                }

                const src = $(this).attr('src');
                const alt = $(this).attr('alt') || 'Project Image';

                // Find all images in the same container (for projects with multiple images)
                const container = $(this).closest('.card');
                const images = [];

                if (container.length > 0) {
                    // If image is in a card, get all images from that card
                    container.find('img').each(function () {
                        images.push({
                            src: $(this).attr('src'),
                            alt: $(this).attr('alt') || 'Project Image'
                        });
                    });
                } else {
                    // Otherwise just use the clicked image
                    images.push({
                        src: src,
                        alt: alt
                    });
                }

                // Clear existing carousel items
                $('#modalCarouselInner').empty();
                $('#modalSliderDots').empty();

                // Add all images to the carousel
                images.forEach((image, index) => {
                    const isActive = (image.src === src) ? 'active' : '';

                    // Add carousel item
                    $('#modalCarouselInner').append(`
                        <div class="carousel-item ${isActive}">
                            <div class="d-flex justify-content-center align-items-center" style="background-color: transparent;">
                                <img src="${image.src}" class="img-fluid" alt="${image.alt}"
                                     style="max-width: 100%; max-height: 85vh; object-fit: contain; display: block; margin: auto; border-radius: 8px; box-shadow: 0 5px 15px rgba(0,0,0,0.1);">
                            </div>
                        </div>
                    `);

                    // Add dot indicator
                    $('#modalSliderDots').append(`
                        <div class="modal-slider-dot ${isActive}" data-bs-target="#modalSlider" data-bs-slide-to="${index}"></div>
                    `);
                });

                // Show the modal
                const imageModal = new bootstrap.Modal(document.getElementById('imageModal'));
                imageModal.show();

                // Add modal-open class to body to hide sticky bar
                $('body').addClass('modal-open');

                // Initialize dot indicators functionality
                initModalDots();
            });

            // Function to initialize dot indicators
            function initModalDots() {
                // Handle modal dot indicators click
                $(document).off('click', '.modal-slider-dot').on('click', '.modal-slider-dot', function () {
                    const index = $(this).index();
                    $('#modalSlider').carousel(index);

                    // Update active dot
                    $('.modal-slider-dot').removeClass('active');
                    $(this).addClass('active');
                });

                // Update dots when carousel slides
                $('#modalSlider').off('slide.bs.carousel').on('slide.bs.carousel', function (e) {
                    const index = e.to;
                    $('.modal-slider-dot').removeClass('active');
                    $(`.modal-slider-dot:eq(${index})`).addClass('active');
                });
            }

            // Initialize dot indicators on page load
            initModalDots();
        });
    </script>

    <script>
        $(document).ready(function () {
            // Video testimonials lazy loading
            let videoTestimonialsLoaded = false;

            function loadVideoTestimonials() {
                if (videoTestimonialsLoaded) return;

                // Show loading indicator
                $('#video-testimonials-loading').show();

                // Create video testimonials HTML
                const videoTestimonialsData = <?php echo json_encode($video_testimonials); ?>;
                let videoTestimonialsHtml = '<div class="owl-carousel video-slider position-relative">';

                videoTestimonialsData.forEach(function(testimonial) {
                    videoTestimonialsHtml += `
                        <div class="video-slide text-center">
                            <div class="video-box position-relative">
                                <img src="${testimonial.thumbnail_url}" loading="lazy" alt="Video Thumbnail" class="img-fluid rounded">
                                <a href="#" class="play-btn position-absolute top-50 start-50 translate-middle"
                                    data-bs-toggle="modal" data-bs-target="#videoModal"
                                    data-video="${testimonial.video_url}">
                                    <i class="fas fa-play-circle fa-3x"></i>
                                </a>
                            </div>
                            <p class="mt-3">${testimonial.name.toUpperCase()} <br><small>${testimonial.role}</small></p>
                        </div>
                    `;
                });

                videoTestimonialsHtml += '</div>';

                // Insert the HTML and initialize carousel
                $('#video-testimonials-container').html(videoTestimonialsHtml);

                // Initialize Owl Carousel for video testimonials
                $('.owl-carousel').owlCarousel({
                    loop: true,
                    margin: 10,
                    nav: true,
                    autoplay: true,
                    dots: true,
                    autoplayTimeout: 5000,
                    responsive: {
                        0: {
                            items: 1
                        },
                        600: {
                            items: 2
                        },
                        1000: {
                            items: 3
                        }
                    }
                });

                // Hide loading indicator
                $('#video-testimonials-loading').hide();
                videoTestimonialsLoaded = true;
            }

            // Check if video testimonials section is in viewport
            function isVideoTestimonialsInViewport() {
                const element = $('#video-testimonials-section')[0];
                if (!element) return false;

                const rect = element.getBoundingClientRect();
                return (
                    rect.top <= (window.innerHeight || document.documentElement.clientHeight) &&
                    rect.bottom >= 0
                );
            }

            // Load video testimonials when scrolling to the section
            $(window).on('scroll', function() {
                if (isVideoTestimonialsInViewport()) {
                    loadVideoTestimonials();
                }
            });

            // Also check on page load in case the section is already visible
            if (isVideoTestimonialsInViewport()) {
                loadVideoTestimonials();
            }

            // Handle video modal
            $(document).on('show.bs.modal', '#videoModal', function (event) {
                var button = $(event.relatedTarget) // Button that triggered the modal
                var videoUrl = button.data('video'); // Get video URL
                var embedUrl = videoUrl.replace("watch?v=", "embed/"); // Convert YouTube link to embed link
                $('#testimonialVideo').attr('src', embedUrl);

                // Add modal-open class to body to hide sticky bar
                $('body').addClass('modal-open');
            });

            // Clear the iframe src when modal is closed to stop the video
            $('#videoModal').on('hidden.bs.modal', function () {
                $('#testimonialVideo').attr('src', '');

                // Make sure the modal-open class is removed
                $('body').removeClass('modal-open');
            });

            // Lazy load projects when user scrolls to the projects section
            let projectsLoaded = false;

            function loadProjects() {
                if (projectsLoaded) return;

                // Show loading indicator
                $('#projects-loading').show();

                // Fetch projects via AJAX
                $.ajax({
                    url: '<?php echo base_url("home/get_projects_ajax"); ?>',
                    type: 'GET',
                    dataType: 'json',
                    success: function (response) {
                        if (response.status === 'success') {
                            // Hide loading indicator
                            $('#projects-loading').hide();

                            // Render web projects
                            if (response.web_projects && response.web_projects.length > 0) {
                                let webProjectsHtml = '';
                                $.each(response.web_projects, function (index, project) {
                                    // Check if project has multiple images
                                    const hasMultipleImages = project.images && project.images.length > 1;

                                    webProjectsHtml += `
                                        <div class="col-6 col-md-6 mb-4">
                                            <div class="card custom-card">
                                                ${hasMultipleImages ? `
                                                    <div class="project-slider" data-project-id="${project.id}">
                                                        <div class="slider-container">
                                                            ${project.images.map((image, imgIndex) => `
                                                                <div class="slider-item">
                                                                    <img src="<?php echo base_url('uploads/'); ?>${image.image_name}"
                                                                        loading="lazy" alt="${project.title}"
                                                                        data-image-index="${imgIndex}"
                                                                        data-project-id="${project.id}">
                                                                </div>
                                                            `).join('')}
                                                        </div>

                                                        <!-- Navigation Arrows -->
                                                        <div class="slider-nav">
                                                            <button class="slider-prev"><i class="fas fa-chevron-left"></i></button>
                                                            <button class="slider-next"><i class="fas fa-chevron-right"></i></button>
                                                        </div>

                                                        <!-- Dots Indicator -->
                                                        <div class="slider-dots">
                                                            ${project.images.map((image, imgIndex) => `
                                                                <div class="slider-dot ${imgIndex === 0 ? 'active' : ''}"
                                                                    data-index="${imgIndex}"></div>
                                                            `).join('')}
                                                        </div>
                                                    </div>
                                                ` : `
                                                    <img src="<?php echo base_url('uploads/'); ?>${project.image_name || (project.images && project.images[0] ? project.images[0].image_name : '')}"
                                                        class="d-block w-100 custom-img" loading="lazy" alt="${project.title}">
                                                `}
                                                <div class="card-body">
                                                    <h5 class="card-title">${project.title}</h5>
                                                    <p class="card-text">${project.description}</p>
                                                    ${project.project_url ?
                                            `<a href="${project.project_url}" target="_blank" class="btn btn-sm btn-primary">
                                                            <i class="fas fa-external-link-alt"></i> View Project
                                                        </a>` : ''}
                                                </div>
                                            </div>
                                        </div>
                                    `;
                                });
                                $('#web-projects-container').html(webProjectsHtml);
                            } else {
                                $('#web-projects-container').html('<div class="col-12 text-center"><p>No web projects found.</p></div>');
                            }

                            // Render app projects
                            if (response.app_projects && response.app_projects.length > 0) {
                                let appProjectsHtml = '';
                                $.each(response.app_projects, function (index, project) {
                                    // Check if project has multiple images
                                    const hasMultipleImages = project.images && project.images.length > 1;

                                    appProjectsHtml += `
                                        <div class="col-6 col-md-6 mb-4">
                                            <div class="card custom-card">
                                                ${hasMultipleImages ? `
                                                    <div class="project-slider" data-project-id="${project.id}">
                                                        <div class="slider-container">
                                                            ${project.images.map((image, imgIndex) => `
                                                                <div class="slider-item">
                                                                    <img src="<?php echo base_url('uploads/'); ?>${image.image_name}"
                                                                        loading="lazy" alt="${project.title}"
                                                                        data-image-index="${imgIndex}"
                                                                        data-project-id="${project.id}">
                                                                </div>
                                                            `).join('')}
                                                        </div>

                                                        <!-- Navigation Arrows -->
                                                        <div class="slider-nav">
                                                            <button class="slider-prev"><i class="fas fa-chevron-left"></i></button>
                                                            <button class="slider-next"><i class="fas fa-chevron-right"></i></button>
                                                        </div>

                                                        <!-- Dots Indicator -->
                                                        <div class="slider-dots">
                                                            ${project.images.map((image, imgIndex) => `
                                                                <div class="slider-dot ${imgIndex === 0 ? 'active' : ''}"
                                                                    data-index="${imgIndex}"></div>
                                                            `).join('')}
                                                        </div>
                                                    </div>
                                                ` : `
                                                    <img src="<?php echo base_url('uploads/'); ?>${project.image_name || (project.images && project.images[0] ? project.images[0].image_name : '')}"
                                                        class="d-block w-100 custom-img" loading="lazy" alt="${project.title}">
                                                `}
                                                <div class="card-body">
                                                    <h5 class="card-title">${project.title}</h5>
                                                    <p class="card-text">${project.description}</p>
                                                    ${project.project_url ?
                                            `<a href="${project.project_url}" target="_blank" class="btn btn-sm btn-primary">
                                                            <i class="fas fa-external-link-alt"></i> View Project
                                                        </a>` : ''}
                                                </div>
                                            </div>
                                        </div>
                                    `;
                                });
                                $('#app-projects-container').html(appProjectsHtml);
                            } else {
                                $('#app-projects-container').html('<div class="col-12 text-center"><p>No app projects found.</p></div>');
                            }

                            // Initialize all project sliders
                            initProjectSliders();

                            // Setup image click handlers for the newly loaded images
                            $('#web-projects-container img, #app-projects-container img').on('click', function () {
                                // Skip if this is inside a modal or has a parent with data-bs-toggle attribute
                                if ($(this).closest('.modal').length > 0 || $(this).closest('[data-bs-toggle]').length > 0) {
                                    return;
                                }

                                const src = $(this).attr('src');
                                const alt = $(this).attr('alt') || 'Project Image';

                                // Find all images in the same container (for projects with multiple images)
                                const container = $(this).closest('.card');
                                const images = [];

                                if (container.length > 0) {
                                    // If image is in a card, get all images from that card
                                    container.find('img').each(function () {
                                        images.push({
                                            src: $(this).attr('src'),
                                            alt: $(this).attr('alt') || 'Project Image'
                                        });
                                    });
                                } else {
                                    // Otherwise just use the clicked image
                                    images.push({
                                        src: src,
                                        alt: alt
                                    });
                                }

                                // Clear existing carousel items
                                $('#modalCarouselInner').empty();
                                $('#modalSliderDots').empty();

                                // Add all images to the carousel
                                images.forEach((image, index) => {
                                    const isActive = (image.src === src) ? 'active' : '';

                                    // Add carousel item
                                    $('#modalCarouselInner').append(`
                                        <div class="carousel-item ${isActive}">
                                            <div class="d-flex justify-content-center align-items-center" style="background-color: transparent;">
                                                <img src="${image.src}" class="img-fluid" alt="${image.alt}"
                                                     style="max-width: 100%; max-height: 85vh; object-fit: contain; display: block; margin: auto; border-radius: 8px; box-shadow: 0 5px 15px rgba(0,0,0,0.1);">
                                            </div>
                                        </div>
                                    `);

                                    // Add dot indicator
                                    $('#modalSliderDots').append(`
                                        <div class="modal-slider-dot ${isActive}" data-bs-target="#modalSlider" data-bs-slide-to="${index}"></div>
                                    `);
                                });

                                // Show the modal
                                const imageModal = new bootstrap.Modal(document.getElementById('imageModal'));
                                imageModal.show();

                                // Add modal-open class to body to hide sticky bar
                                $('body').addClass('modal-open');

                                // Initialize dot indicators functionality
                                initModalDots();
                            });

                            projectsLoaded = true;
                        } else {
                            $('#projects-loading').html('<p class="text-danger">Error loading projects. Please refresh the page.</p>');
                        }
                    },
                    error: function () {
                        $('#projects-loading').html('<p class="text-danger">Error loading projects. Please refresh the page.</p>');
                    }
                });
            }

            // Function to initialize all project sliders
            function initProjectSliders() {
                $('.project-slider').each(function () {
                    const slider = $(this);
                    const container = slider.find('.slider-container');
                    const items = slider.find('.slider-item');
                    const totalItems = items.length;
                    let currentIndex = 0;

                    // Skip if already initialized
                    if (slider.data('initialized')) return;
                    slider.data('initialized', true);

                    // Set initial position
                    updateSliderPosition();

                    // Handle next button click
                    slider.find('.slider-next').on('click', function (e) {
                        e.stopPropagation();
                        currentIndex = (currentIndex + 1) % totalItems;
                        updateSliderPosition();
                    });

                    // Handle previous button click
                    slider.find('.slider-prev').on('click', function (e) {
                        e.stopPropagation();
                        currentIndex = (currentIndex - 1 + totalItems) % totalItems;
                        updateSliderPosition();
                    });

                    // Handle dot click
                    slider.find('.slider-dot').on('click', function (e) {
                        e.stopPropagation();
                        currentIndex = $(this).data('index');
                        updateSliderPosition();
                    });

                    // Function to update slider position
                    function updateSliderPosition() {
                        container.css('transform', `translateX(-${currentIndex * 100}%)`);

                        // Update active dot
                        slider.find('.slider-dot').removeClass('active');
                        slider.find(`.slider-dot[data-index="${currentIndex}"]`).addClass('active');
                    }

                    // Auto-rotate slider every 8 seconds (slower rotation as requested)
                    const intervalId = setInterval(function () {
                        currentIndex = (currentIndex + 1) % totalItems;
                        updateSliderPosition();
                    }, 8000);

                    // Store interval ID for cleanup
                    slider.data('intervalId', intervalId);
                });
            }

            // Check if projects section is in viewport and load projects
            function isElementInViewport(el) {
                if (typeof jQuery === "function" && el instanceof jQuery) {
                    el = el[0];
                }
                const rect = el.getBoundingClientRect();
                return (
                    rect.top <= (window.innerHeight || document.documentElement.clientHeight) &&
                    rect.bottom >= 0
                );
            }

            // Initially hide the loading indicator
            $('#projects-loading').hide();

            // Load projects when scrolling to the section
            $(window).on('scroll', function () {
                if (isElementInViewport($('#projects-section'))) {
                    loadProjects();
                }
            });

            // Also check on page load in case the section is already visible
            if (isElementInViewport($('#projects-section'))) {
                loadProjects();
            }
        });
    </script>

    <!-- Certificate Lazy Loading Script -->
    <script>
        $(document).ready(function () {
            // Track which certificates have been loaded
            const loadedCertificates = {
                gst: false,
                msme: false,
                iso: false,
                startup: false
            };

            // Certificate URLs
            const certificateUrls = {
                gst: '<?php echo base_url('assets/certificates/rc_gst.pdf'); ?>',
                msme: '<?php echo base_url('assets/certificates/Print_Udyam_Registration_Certificate.pdf'); ?>',
                iso: '<?php echo base_url('assets/certificates/ARKNOX_QMS_iso.pdf'); ?>',
                startup: '<?php echo base_url('assets/certificates/startup.pdf'); ?>'
            };

            // Function to load certificate
            function loadCertificate(type) {
                if (loadedCertificates[type]) {
                    return; // Already loaded
                }

                const iframe = $(`#${type}Iframe`);
                const loader = $(`#${type}Loader`);

                // Set iframe source
                iframe.attr('src', certificateUrls[type]);

                // Handle iframe load event
                iframe.on('load', function () {
                    loader.hide();
                    iframe.show();
                    loadedCertificates[type] = true;
                });

                // Handle iframe error (fallback)
                iframe.on('error', function () {
                    loader.html(`
                        <div class="text-center p-4">
                            <i class="fas fa-exclamation-triangle text-warning fa-3x mb-3"></i>
                            <p class="text-danger">Error loading certificate. Please try again.</p>
                            <button class="btn btn-primary btn-sm" onclick="location.reload()">Refresh Page</button>
                        </div>
                    `);
                });
            }

            // Handle modal show events for each certificate
            $('#gstModal').on('show.bs.modal', function () {
                loadCertificate('gst');
            });

            $('#msmeModal').on('show.bs.modal', function () {
                loadCertificate('msme');
            });

            $('#isoModal').on('show.bs.modal', function () {
                loadCertificate('iso');
            });

            $('#startupModal').on('show.bs.modal', function () {
                loadCertificate('startup');
            });

            // Handle modal hide events to clean up
            $('.modal').on('hidden.bs.modal', function () {
                const modalId = $(this).attr('id');
                const type = modalId.replace('Modal', '');

                // Reset iframe src to stop loading if still in progress
                if (!loadedCertificates[type]) {
                    $(`#${type}Iframe`).attr('src', '');
                    $(`#${type}Loader`).show();
                    $(`#${type}Iframe`).hide();
                }
            });
        });
    </script>

</body>

</html>