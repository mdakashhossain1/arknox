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

    <!-- Kursor.js CSS -->
    <link rel="stylesheet" href="https://unpkg.com/kursor/dist/kursor.css">

    <style>
        /* Hero Section Styles - Extech Design */
        .hero-section {
            min-height: 100vh;
            display: flex;
            align-items: center;
            position: relative;
            overflow: hidden;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 50%, #F25C05 100%);
            padding: 150px 0 80px;
            margin-top: -150px;
        }

        .hero-section::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: radial-gradient(circle at 30% 50%, rgba(255, 255, 255, 0.1) 0%, transparent 50%);
            z-index: 1;
        }


        .hero-shape-left {
            position: absolute;
            left: 0;
            bottom: 0;
            z-index: 1;
            max-width: 100%;
            height: auto;
        }

        .hero-shape-right {
            position: absolute;
            right: 0;
            bottom: 0;
            z-index: 1;
            max-width: 100%;
            height: auto;
        }

        .hero-content {
            position: relative;
            z-index: 2;
            color: white;
            text-align: left;
            padding-right: 30px;
        }

        .hero-tagline {
            display: inline-block;
            background: rgba(255, 255, 255, 0.2);
            border: 2px solid rgba(255, 255, 255, 0.3);
            border-radius: 50px;
            padding: 10px 20px;
            margin-bottom: 30px;
            font-size: 0.9rem;
            font-weight: 500;
            backdrop-filter: blur(10px);
        }

        .hero-tagline i {
            margin-right: 8px;
        }

        .hero-title {
            font-size: 3.5rem;
            font-weight: 800;
            margin-bottom: 2rem;
            line-height: 1.2;
            color: white;
        }

        .hero-features {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 15px;
            margin-bottom: 2.5rem;
        }

        .hero-feature {
            display: flex;
            align-items: center;
            gap: 10px;
            font-size: 1rem;
            font-weight: 500;
        }

        .hero-feature i {
            color: #FFD700;
            font-size: 1.2rem;
        }

        .hero-buttons {
            display: flex;
            gap: 1rem;
            flex-wrap: wrap;
        }

        .hero-btn-primary {
            background: linear-gradient(135deg, #FFB800 0%, #FF8C00 100%);
            color: white;
            padding: 15px 35px;
            border-radius: 8px;
            font-weight: 700;
            text-decoration: none;
            display: inline-flex;
            align-items: center;
            gap: 10px;
            transition: all 0.3s ease;
            border: none;
            box-shadow: 0 4px 15px rgba(0, 0, 0, 0.2);
        }

        .hero-btn-primary:hover {
            transform: translateY(-2px);
            box-shadow: 0 6px 20px rgba(0, 0, 0, 0.3);
            color: white;
        }

        .hero-btn-primary i {
            font-size: 1.1rem;
        }

        .hero-image-container {
            position: relative;
            z-index: 2;
            height: 100%;
            display: flex;
            align-items: center;
            justify-content: center;
        }

        /* Hide mobile image on desktop */
        .hero-image-mobile {
            display: none;
        }

        /* Show desktop image on desktop */
        .hero-image-desktop {
            display: flex;
        }

        .hero-image-slideshow {
            position: relative;
            width: 100%;
            height: 100%;
        }

        .hero-person-image {
            position: absolute;
            top: 0;
            left: 0;
            max-width: 100%;
            height: auto;
            z-index: 1;
            opacity: 0;
            filter: blur(10px);
            transform: scale(1.05);
            transition: opacity 1.5s ease-in-out, filter 1.5s ease-in-out, transform 1.5s ease-in-out;
            border-radius: 20px;
        }

        .hero-person-image.active {
            opacity: 1;
            filter: blur(0px);
            transform: scale(1);
            position: relative;
        }

        .floating-badge {
            position: absolute;
            background: rgba(255, 255, 255, 0.95);
            padding: 12px 20px;
            border-radius: 50px;
            font-weight: 600;
            box-shadow: 0 4px 15px rgba(0, 0, 0, 0.15);
            animation: float 3s ease-in-out infinite;
            backdrop-filter: blur(10px);
            z-index: 10;
        }

        .badge-solution {
            top: 20%;
            left: -10%;
            background: linear-gradient(135deg, rgba(139, 92, 246, 0.95), rgba(168, 85, 247, 0.95));
            color: white;
        }

        .badge-solution::after {
            content: '';
            position: absolute;
            right: -10px;
            top: 50%;
            transform: translateY(-50%);
            width: 0;
            height: 0;
            border-top: 10px solid transparent;
            border-bottom: 10px solid transparent;
            border-left: 10px solid rgba(168, 85, 247, 0.95);
        }

        .badge-technology {
            top: 30%;
            right: -5%;
            background: linear-gradient(135deg, rgba(59, 130, 246, 0.95), rgba(37, 99, 235, 0.95));
            color: white;
        }

        .badge-technology::after {
            content: '';
            position: absolute;
            left: -10px;
            top: 50%;
            transform: translateY(-50%);
            width: 0;
            height: 0;
            border-top: 10px solid transparent;
            border-bottom: 10px solid transparent;
            border-right: 10px solid rgba(59, 130, 246, 0.95);
        }

        .badge-innovation {
            bottom: 25%;
            right: 10%;
            background: linear-gradient(135deg, rgba(16, 185, 129, 0.95), rgba(5, 150, 105, 0.95));
            color: white;
            animation-delay: 0.5s;
        }

        .badge-innovation::after {
            content: '';
            position: absolute;
            top: -10px;
            left: 50%;
            transform: translateX(-50%);
            width: 0;
            height: 0;
            border-left: 10px solid transparent;
            border-right: 10px solid transparent;
            border-bottom: 10px solid rgba(16, 185, 129, 0.95);
        }

        .badge-quality {
            top: 60%;
            left: 5%;
            background: linear-gradient(135deg, rgba(242, 92, 5, 0.95), rgba(255, 133, 52, 0.95));
            color: white;
            animation-delay: 1s;
        }

        .badge-quality::after {
            content: '';
            position: absolute;
            bottom: -10px;
            left: 50%;
            transform: translateX(-50%);
            width: 0;
            height: 0;
            border-left: 10px solid transparent;
            border-right: 10px solid transparent;
            border-top: 10px solid rgba(255, 133, 52, 0.95);
        }

        @keyframes float {
            0%, 100% {
                transform: translateY(0px);
            }
            50% {
                transform: translateY(-15px);
            }
        }

        .hero-reviews {
            position: relative;
            display: flex;
            gap: 30px;
            z-index: 4;
            background: rgba(255, 255, 255, 0.95);
            padding: 20px 40px;
            border-radius: 15px;
            box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
            backdrop-filter: blur(10px);
            margin-top: 60px;
            justify-content: center;
            align-items: center;
        }

        .review-item {
            display: flex;
            align-items: center;
            gap: 15px;
        }

        .review-logo {
            display: flex;
            align-items: center;
            gap: 8px;
            font-weight: 700;
            color: #333;
        }

        .review-logo i {
            font-size: 1.5rem;
        }

        .trustpilot-logo {
            color: #00B67A;
        }

        .google-logo {
            color: #4285F4;
        }

        .review-details {
            display: flex;
            flex-direction: column;
        }

        .review-stars {
            color: #FFD700;
            font-size: 0.9rem;
            margin-bottom: 3px;
        }

        .review-count {
            font-size: 0.85rem;
            color: #666;
            font-weight: 500;
        }

        .review-avatars {
            display: flex;
            margin-left: 10px;
        }

        .review-avatars img {
            height: 35px;
            width: auto;
        }

        /* Scrolling Marquee Banner Styles */
        .marquee-section {
            position: relative;
            overflow: hidden;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 50%, #F25C05 100%);
            padding: 25px 0;
            transform: skewY(-2deg);
            margin: -50px 0 60px 0;
            box-shadow: 0 10px 30px rgba(0, 0, 0, 0.2);
            z-index: 10;
            isolation: isolate;
        }

        /* Left blur effect */
        .marquee-section::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            width: 200px;
            height: 100%;
            background: linear-gradient(to right, rgba(242, 92, 5, 1), transparent);
            z-index: 2;
            pointer-events: none;
        }

        /* Right blur effect */
        .marquee-section::after {
            content: '';
            position: absolute;
            top: 0;
            right: 0;
            width: 200px;
            height: 100%;
            background: linear-gradient(to left, rgba(242, 92, 5, 1), transparent);
            z-index: 2;
            pointer-events: none;
        }

        .marquee-content {
            display: flex;
            animation: marquee 40s linear infinite;
            white-space: nowrap;
        }

        .marquee-item {
            display: inline-flex;
            align-items: center;
            padding: 0 60px;
            font-size: 1.8rem;
            font-weight: 700;
            color: #ffffff;
            text-transform: uppercase;
            letter-spacing: 3px;
            font-style: italic;
            text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.3);
        }

        .marquee-star {
            color: #FFD700;
            font-size: 1.5rem;
            margin: 0 15px;
            animation: starPulse 2s ease-in-out infinite;
        }

        @keyframes marquee {
            0% {
                transform: translateX(0);
            }
            100% {
                transform: translateX(-50%);
            }
        }

        @keyframes starPulse {
            0%, 100% {
                transform: scale(1);
                opacity: 1;
            }
            50% {
                transform: scale(1.2);
                opacity: 0.8;
            }
        }

        /* Responsive adjustments */
        @media (max-width: 768px) {
            .marquee-section {
                padding: 20px 0;
                margin: -40px 0 40px 0;
            }

            .marquee-item {
                font-size: 1.3rem;
                padding: 0 40px;
                letter-spacing: 2px;
            }

            .marquee-star {
                font-size: 1.2rem;
                margin: 0 10px;
            }
        }

        @media (max-width: 480px) {
            .marquee-section {
                padding: 15px 0;
                margin: -30px 0 30px 0;
            }

            .marquee-item {
                font-size: 1rem;
                padding: 0 30px;
                letter-spacing: 1px;
            }

            .marquee-star {
                font-size: 1rem;
                margin: 0 8px;
            }
        }

        /* Trusted by Leading Brands Section */
        .trusted-brands-section {
            background: #ffffff;
            padding: 80px 0;
            text-align: center;
        }

        .trusted-brands-title {
            font-size: 2.5rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 1rem;
        }

        .trusted-brands-title .highlight {
            color: #F25C05;
        }

        .trusted-brands-subtitle {
            font-size: 1.1rem;
            color: #666;
            margin-bottom: 3rem;
            max-width: 700px;
            margin-left: auto;
            margin-right: auto;
        }

        .brands-container {
            display: flex;
            flex-direction: column;
            gap: 20px;
            overflow: hidden;
            padding: 0;
            position: relative;
        }

        /* Left blur effect */
        .brands-container::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            width: 150px;
            height: 100%;
            background: linear-gradient(to right, #ffffff, transparent);
            z-index: 10;
            pointer-events: none;
        }

        /* Right blur effect */
        .brands-container::after {
            content: '';
            position: absolute;
            top: 0;
            right: 0;
            width: 150px;
            height: 100%;
            background: linear-gradient(to left, #ffffff, transparent);
            z-index: 10;
            pointer-events: none;
        }

        .brand-row {
            display: flex;
            gap: 15px;
            animation-timing-function: linear;
            animation-iteration-count: infinite;
            white-space: nowrap;
        }

        /* Pause animation on hover */
        .brand-row:hover {
            animation-play-state: paused;
        }

        /* Row 1: Left to Right - Slow */
        .brand-row-1 {
            animation: scrollLeft 30s linear infinite;
        }

        /* Row 2: Right to Left - Medium */
        .brand-row-2 {
            animation: scrollRight 25s linear infinite;
        }

        /* Row 3: Left to Right - Fast */
        .brand-row-3 {
            animation: scrollLeft 20s linear infinite;
        }

        /* Row 4: Right to Left - Slow */
        .brand-row-4 {
            animation: scrollRight 28s linear infinite;
        }

        .brand-badge {
            background: transparent;
            color: #F25C05;
            padding: 12px 30px;
            border-radius: 50px;
            font-size: 1rem;
            font-weight: 600;
            transition: all 0.3s ease;
            cursor: pointer;
            flex-shrink: 0;
        }

        /* Brand color classes - Orange (Always visible) */
        .brand-orange {
            border: 3px solid #F25C05;
            color: #F25C05;
            box-shadow: 0 0 15px rgba(242, 92, 5, 0.3);
        }

        /* Brand color classes - Purple (Always visible) */
        .brand-purple {
            border: 3px solid #8B5CF6;
            color: #8B5CF6;
            box-shadow: 0 0 15px rgba(139, 92, 246, 0.3);
        }

        /* Brand color classes - Blue (Always visible) */
        .brand-blue {
            border: 3px solid #3B82F6;
            color: #3B82F6;
            box-shadow: 0 0 15px rgba(59, 130, 246, 0.3);
        }

        /* Brand color classes - Green (Always visible) */
        .brand-green {
            border: 3px solid #10B981;
            color: #10B981;
            box-shadow: 0 0 15px rgba(16, 185, 129, 0.3);
        }

        @keyframes scrollLeft {
            0% {
                transform: translateX(0);
            }
            100% {
                transform: translateX(-50%);
            }
        }

        @keyframes scrollRight {
            0% {
                transform: translateX(-50%);
            }
            100% {
                transform: translateX(0);
            }
        }

        /* Custom Scrollbar Styling */
        /* Firefox */
        * {
            scrollbar-width: thin;
            scrollbar-color: #F25C05 #f0f0f0;
        }

        /* Chrome, Edge, Safari */
        ::-webkit-scrollbar {
            width: 12px;
            height: 12px;
        }

        ::-webkit-scrollbar-track {
            background: #f0f0f0;
        }

        ::-webkit-scrollbar-thumb {
            background: linear-gradient(180deg, #F25C05 0%, #ff8534 100%);
            border-radius: 6px;
        }

        ::-webkit-scrollbar-thumb:hover {
            background: #F25C05;
        }

        /* Responsive adjustments for trusted brands */
        @media (max-width: 768px) {
            .trusted-brands-section {
                padding: 60px 0;
            }

            .trusted-brands-title {
                font-size: 2rem;
            }

            .trusted-brands-subtitle {
                font-size: 1rem;
                margin-bottom: 2rem;
            }

            .brand-badge {
                padding: 10px 20px;
                font-size: 0.9rem;
            }

            .brands-container {
                gap: 10px;
            }
        }

        @media (max-width: 480px) {
            .trusted-brands-title {
                font-size: 1.6rem;
            }

            .brand-badge {
                padding: 8px 16px;
                font-size: 0.85rem;
            }
        }

        /* Service Cards Modern Design */
        .service-card {
            background: white;
            border-radius: 15px;
            padding: 2rem;
            text-align: center;
            transition: all 0.3s ease;
            border: 1px solid #f0f0f0;
            height: 100%;
            box-shadow: 0 2px 10px rgba(0,0,0,0.05);
        }

        .service-card:hover {
            transform: translateY(-10px);
            box-shadow: 0 15px 40px rgba(242, 92, 5, 0.2);
            border-color: #F25C05;
        }

        .service-icon {
            width: 80px;
            height: 80px;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            margin: 0 auto 1.5rem;
            transition: all 0.3s ease;
        }

        .service-card:hover .service-icon {
            transform: scale(1.1) rotate(5deg);
        }

        .service-icon i {
            font-size: 2rem;
            color: white;
        }

        .service-title {
            font-size: 1.3rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 1rem;
        }

        .service-description {
            color: #666;
            font-size: 0.95rem;
            margin-bottom: 1.5rem;
            line-height: 1.6;
        }

        .service-btn {
            color: #F25C05;
            text-decoration: none;
            font-weight: 600;
            transition: all 0.3s ease;
            display: inline-flex;
            align-items: center;
            gap: 5px;
        }

        .service-btn:hover {
            color: #d14e04;
            gap: 10px;
        }

        /* Why Choose Us Section */
        .why-choose-section {
            background: url('<?php echo base_url("assets/images/teamBg1_1.png"); ?>') center/cover no-repeat;
            background-size: cover;
            background-position: center;
            background-attachment: fixed;
            padding: 80px 0;
            position: relative;
        }

        .why-card {
            background: white;
            border-radius: 15px;
            padding: 2rem;
            text-align: center;
            transition: all 0.3s ease;
            height: 100%;
            box-shadow: 0 5px 20px rgba(0,0,0,0.08);
        }

        .why-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 15px 35px rgba(0,0,0,0.15);
        }

        .why-icon {
            font-size: 3rem;
            color: #F25C05;
            margin-bottom: 1rem;
        }

        .why-title {
            font-size: 1.25rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 1rem;
        }

        .why-text {
            color: #666;
            font-size: 0.95rem;
            line-height: 1.6;
        }

        /* Section Title Styling */
        .section-title {
            font-size: 2.5rem;
            font-weight: 800;
            color: #F25C05;
            margin-bottom: 1rem;
            text-align: center;
        }

        .section-subtitle {
            font-size: 1.1rem;
            color: #666;
            text-align: center;
            margin-bottom: 3rem;
            max-width: 700px;
            margin-left: auto;
            margin-right: auto;
        }

        /* We Guarantee You Section Styles */
        .guarantee-section {
            background: linear-gradient(180deg, #ffffff 0%, #fff5f0 100%);
            position: relative;
        }

        .guarantee-card {
            background: white;
            border-radius: 20px;
            padding: 2rem;
            box-shadow: 0 5px 20px rgba(0, 0, 0, 0.08);
            display: flex;
            align-items: flex-start;
            gap: 1.5rem;
            border-left: 5px solid #F25C05;
            transition: all 0.3s ease;
            height: 100%;
        }

        .guarantee-card:hover {
            transform: translateY(-8px) scale(1.02);
            box-shadow: 0 15px 40px rgba(242, 92, 5, 0.25);
            border-left-width: 8px;
        }

        .guarantee-icon {
            flex-shrink: 0;
            width: 65px;
            height: 65px;
            border-radius: 50%;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 1.8rem;
            box-shadow: 0 5px 15px rgba(242, 92, 5, 0.3);
        }

        .guarantee-content {
            flex: 1;
        }

        .guarantee-title {
            font-size: 1.4rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 0.75rem;
            line-height: 1.3;
        }

        .guarantee-text {
            font-size: 1rem;
            color: #666;
            line-height: 1.7;
            margin: 0;
        }

        /* Responsive styles for guarantee cards */
        @media (max-width: 768px) {
            .guarantee-card {
                padding: 1.5rem;
                gap: 1rem;
            }

            .guarantee-icon {
                width: 55px;
                height: 55px;
                font-size: 1.5rem;
            }

            .guarantee-title {
                font-size: 1.2rem;
            }

            .guarantee-text {
                font-size: 0.95rem;
            }
        }

        @media (max-width: 576px) {
            .guarantee-card {
                padding: 1.25rem;
                flex-direction: column;
                align-items: center;
                text-align: center;
            }

            .guarantee-icon {
                width: 60px;
                height: 60px;
            }
        }

        /* Improved Technology Grid */
        .tech-card {
            background: white;
            border-radius: 12px;
            padding: 1.5rem;
            text-align: center;
            transition: all 0.3s ease;
            border: 1px solid #f0f0f0;
            height: 100%;
        }

        .tech-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 10px 25px rgba(242, 92, 5, 0.15);
            border-color: #F25C05;
        }

        .tech-card i, .tech-card svg {
            font-size: 2.5em;
            color: #F25C05;
            margin-bottom: 1rem;
        }

        .tech-card h5 {
            font-size: 1rem;
            font-weight: 600;
            color: #333;
            margin: 0;
        }

        /* Responsive Typography */

        /* Large Tablets and Small Desktops (768px - 991px) */
        @media (min-width: 768px) and (max-width: 991px) {
            .hero-section {
                padding: 120px 0 60px;
            }

            .hero-title {
                font-size: 2.8rem;
            }

            .hero-tagline {
                font-size: 0.85rem;
            }

            .hero-feature {
                font-size: 0.95rem;
            }

            .hero-btn-primary {
                padding: 12px 28px;
                font-size: 0.95rem;
            }

            .hero-image-container {
                margin-top: 30px;
            }

            .floating-badge {
                padding: 10px 16px;
                font-size: 0.85rem;
            }

            .hero-reviews {
                margin-top: 50px;
                padding: 15px 30px;
                gap: 20px;
            }

            .review-logo {
                font-size: 0.9rem;
            }

            .review-stars {
                font-size: 0.8rem;
            }
        }

        /* Mobile and Small Tablets (max-width: 768px) */
        @media (max-width: 768px) {
            .hero-section {
                min-height: auto;
                padding: 80px 0 60px;
            }

            .hero-title {
                font-size: 2rem;
                line-height: 1.3;
            }

            .hero-content {
                padding-right: 0;
                text-align: center;
                margin-bottom: 0;
            }

            .hero-tagline {
                font-size: 0.85rem;
                padding: 8px 15px;
                margin-top: 120px;
            }

            /* Show mobile image, hide desktop image */
            .hero-image-mobile {
                display: flex;
                margin-top: 30px;
                margin-bottom: 30px;
                padding: 0 15px;
            }

            .hero-image-desktop {
                display: none;
            }

            .hero-features {
                grid-template-columns: 1fr;
                gap: 12px;
            }

            .hero-feature {
                justify-content: center;
                font-size: 0.95rem;
            }

            .hero-buttons {
                justify-content: center;
                flex-direction: column;
                align-items: center;
            }

            .hero-btn-primary {
                width: 100%;
                max-width: 300px;
                padding: 14px 30px;
                font-size: 1rem;
                justify-content: center;
            }

            .hero-person-image {
                border-radius: 15px;
            }

            .floating-badge {
                display: none;
            }

            .hero-reviews {
                margin-top: 40px;
                flex-direction: row;
                flex-wrap: wrap;
                gap: 15px;
                padding: 15px 20px;
                justify-content: center;
            }

            .review-avatars img {
                height: 32px;
            }

            .section-title {
                font-size: 1.8rem;
            }

            .service-title {
                font-size: 1.1rem;
            }

        }

        /* Small Mobile Devices (max-width: 576px) */
        @media (max-width: 576px) {
            .hero-section {
                padding: 60px 0 40px;
            }

            .hero-title {
                font-size: 1.75rem;
                margin-bottom: 1.5rem;
            }

            .hero-tagline {
                font-size: 0.8rem;
                padding: 6px 12px;
                margin-bottom: 20px;
            }

            .hero-features {
                gap: 10px;
                margin-bottom: 2rem;
            }

            .hero-feature {
                font-size: 0.9rem;
            }

            .hero-feature i {
                font-size: 1rem;
            }

            .hero-buttons {
                gap: 0.75rem;
            }

            .hero-btn-primary {
                padding: 12px 24px;
                font-size: 0.95rem;
            }

            .hero-image-container {
                margin-top: 25px;
            }

            .hero-person-image {
                border-radius: 12px;
            }

            .hero-reviews {
                padding: 12px 15px;
                gap: 10px;
                margin-top: 30px;
                flex-direction: row;
            }

            .review-item {
                gap: 8px;
                flex: 1;
                min-width: 150px;
                flex-wrap: wrap;
            }

            .review-logo {
                font-size: 0.85rem;
            }

            .review-logo i {
                font-size: 1.1rem;
            }

            .review-stars {
                font-size: 0.7rem;
            }

            .review-count {
                font-size: 0.7rem;
            }

            .review-avatars img {
                height: 30px;
            }

            .section-title {
                font-size: 1.6rem;
            }

            .service-title {
                font-size: 1rem;
            }

        }

        /* Extra Small Devices (max-width: 375px) */
        @media (max-width: 375px) {
            .hero-title {
                font-size: 1.5rem;
            }

            .hero-tagline {
                font-size: 0.75rem;
            }

            .hero-feature {
                font-size: 0.85rem;
            }

            .hero-btn-primary {
                padding: 10px 20px;
                font-size: 0.9rem;
            }

            .hero-reviews {
                padding: 10px 12px;
                gap: 8px;
            }

            .review-item {
                flex-wrap: wrap;
                justify-content: center;
                min-width: 140px;
            }

            .review-logo span {
                font-size: 0.75rem;
            }

            .review-stars {
                font-size: 0.65rem;
            }

            .review-count {
                font-size: 0.65rem;
            }

            .review-avatars img {
                height: 25px;
            }

            .section-title {
                font-size: 1.4rem;
            }
        }

        /* Smooth Animations */
        @keyframes fadeInUp {
            from {
                opacity: 0;
                transform: translateY(30px);
            }
            to {
                opacity: 1;
                transform: translateY(0);
            }
        }

        .animate-fade-in-up {
            animation: fadeInUp 0.8s ease-out;
        }

        /* Carousel Styles */

        /* Vertical Timeline Styles */
        .process-timeline-section {
            background-color: #f8f9fa;
        }

        .timeline {
            position: relative;
            padding: 20px 0;
        }

        /* Center vertical line on desktop */
        .timeline::before {
            content: '';
            position: absolute;
            left: 50%;
            top: 0;
            bottom: 0;
            width: 3px;
            background: linear-gradient(180deg, #F25C05 0%, #ff8534 100%);
            transform: translateX(-50%);
        }

        .timeline-item {
            position: relative;
            width: 100%;
            margin-bottom: 50px;
            display: flex;
        }

        /* Left-aligned items (odd steps) */
        .timeline-item.timeline-left {
            justify-content: flex-end;
            padding-right: calc(50% + 40px);
        }

        /* Right-aligned items (even steps) */
        .timeline-item.timeline-right {
            justify-content: flex-start;
            padding-left: calc(50% + 40px);
        }

        .timeline-content {
            background: white;
            border-radius: 12px;
            padding: 20px;
            box-shadow: 0 5px 20px rgba(0, 0, 0, 0.1);
            position: relative;
            transition: all 0.3s ease;
            max-width: 320px;
        }

        .timeline-content:hover {
            transform: translateY(-5px);
            box-shadow: 0 10px 30px rgba(242, 92, 5, 0.2);
        }

        /* Timeline number circle */
        .timeline-number {
            position: absolute;
            width: 50px;
            height: 50px;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 1.3rem;
            font-weight: 700;
            top: 20px;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
            border: 3px solid white;
            z-index: 2;
        }

        /* Position number for left items */
        .timeline-left .timeline-number {
            right: -65px;
        }

        /* Position number for right items */
        .timeline-right .timeline-number {
            left: -65px;
        }

        /* Timeline icon */
        .timeline-icon {
            width: 40px;
            height: 40px;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            margin: 0 auto 12px;
            color: white;
            font-size: 1.2rem;
        }

        .timeline-title {
            font-size: 1.1rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 10px;
            text-align: center;
        }

        .timeline-description {
            color: #666;
            font-size: 0.85rem;
            line-height: 1.6;
            margin: 0;
            text-align: center;
        }

        /* No connecting lines - removed */

        /* Mobile responsive - Keep alternating design */
        @media (max-width: 991px) {
            .timeline-item {
                margin-bottom: 40px;
            }

            .timeline-content {
                max-width: 350px;
                padding: 25px;
            }

            .timeline-number {
                width: 50px;
                height: 50px;
                font-size: 1.2rem;
            }

            .timeline-left .timeline-number {
                right: -65px;
            }

            .timeline-right .timeline-number {
                left: -65px;
            }

            .timeline-item::before {
                width: 30px;
            }

            .timeline-left::before {
                right: calc(50% - 25px);
            }

            .timeline-right::before {
                left: calc(50% - 25px);
            }
        }

        @media (max-width: 768px) {
            .timeline-content {
                padding: 20px;
                max-width: 300px;
            }

            .timeline-number {
                width: 45px;
                height: 45px;
                font-size: 1.1rem;
            }

            .timeline-left .timeline-number {
                right: -62px;
            }

            .timeline-right .timeline-number {
                left: -62px;
            }

            .timeline-icon {
                width: 35px;
                height: 35px;
                font-size: 1rem;
            }

            .timeline-title {
                font-size: 0.98rem;
            }

            .timeline-description {
                font-size: 0.82rem;
            }

            .timeline-item::before {
                width: 25px;
            }
        }

        @media (max-width: 576px) {
            .section-title {
                font-size: 1.85rem;
            }

            .section-subtitle {
                font-size: 0.92rem;
                padding: 0 15px;
            }

            .timeline-content {
                padding: 18px;
                max-width: 250px;
            }

            .timeline-number {
                width: 42px;
                height: 42px;
                font-size: 1rem;
            }

            .timeline-left .timeline-number {
                right: -61px;
            }

            .timeline-right .timeline-number {
                left: -61px;
            }

            .timeline-icon {
                width: 30px;
                height: 30px;
                font-size: 0.9rem;
            }

            .timeline-title {
                font-size: 0.9rem;
                margin-bottom: 8px;
            }

            .timeline-description {
                font-size: 0.75rem;
                line-height: 1.5;
            }

            .timeline-item::before {
                width: 22px;
            }

            .timeline-left::before {
                right: calc(50% - 22px);
            }

            .timeline-right::before {
                left: calc(50% - 22px);
            }
        }

        @media (max-width: 480px) {
            .section-title {
                font-size: 1.65rem;
            }

            .section-subtitle {
                font-size: 0.88rem;
                padding: 0 10px;
            }

            .timeline-content {
                padding: 15px;
                max-width: 220px;
            }

            .timeline-number {
                width: 38px;
                height: 38px;
                font-size: 0.95rem;
            }

            .timeline-left .timeline-number {
                right: -59px;
            }

            .timeline-right .timeline-number {
                left: -59px;
            }

            .timeline-icon {
                width: 28px;
                height: 28px;
                font-size: 0.8rem;
            }

            .timeline-title {
                font-size: 0.85rem;
            }

            .timeline-description {
                font-size: 0.72rem;
            }

            .timeline-item::before {
                width: 18px;
            }

            .timeline-left::before {
                right: calc(50% - 19px);
            }

            .timeline-right::before {
                left: calc(50% - 19px);
            }
        }

        /* Certification Section Styles */
        .certification-section {
            background: linear-gradient(180deg, #f8f9fa 0%, #ffffff 100%);
            padding: 80px 0 !important;
        }

        .certification-card {
            background: white;
            border-radius: 15px;
            padding: 1.5rem;
            text-align: center;
            transition: all 0.4s ease;
            border: 1px solid #f0f0f0;
            height: 100%;
            box-shadow: 0 2px 10px rgba(0,0,0,0.05);
            display: flex;
            align-items: center;
            justify-content: center;
        }

        .certification-card:hover {
            transform: translateY(-10px) scale(1.05);
            box-shadow: 0 15px 40px rgba(242, 92, 5, 0.25);
            border-color: #F25C05;
        }

        .certification-card img {
            width: 100%;
            height: auto;
            max-height: 120px;
            object-fit: contain;
            filter: grayscale(30%);
            transition: all 0.4s ease;
        }

        .certification-card:hover img {
            filter: grayscale(0%);
            transform: scale(1.05);
        }

        @media (max-width: 768px) {
            .certification-section {
                padding: 60px 0 !important;
            }

            .certification-card {
                padding: 1rem;
            }

            .certification-card img {
                max-height: 80px;
            }
        }

        /* Achievement Section Styles */
        .stats-section {
            background: #ffffff;
            padding: 80px 0;
        }

        .achievement-card {
            background: white;
            border-radius: 20px;
            padding: 2.5rem 2rem;
            text-align: center;
            transition: all 0.4s cubic-bezier(0.175, 0.885, 0.32, 1.275);
            border: 1px solid #f0f0f0;
            box-shadow: 0 5px 20px rgba(0,0,0,0.08);
            height: 100%;
            position: relative;
            overflow: hidden;
        }

        .achievement-card::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            width: 100%;
            height: 4px;
            background: linear-gradient(90deg, #F25C05 0%, #ff8534 100%);
            border-radius: 20px 20px 0 0;
        }

        .achievement-card:hover {
            transform: translateY(-15px);
            box-shadow: 0 20px 50px rgba(242, 92, 5, 0.3);
            border-color: rgba(242, 92, 5, 0.3);
        }

        .achievement-icon {
            font-size: 3em;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            margin-bottom: 1rem;
            transition: all 0.4s ease;
            display: inline-block;
        }

        .achievement-card:hover .achievement-icon {
            transform: rotateY(360deg) scale(1.1);
        }

        .achievement-number {
            font-size: 3rem;
            font-weight: 800;
            color: #333;
            margin-bottom: 0.5rem;
            line-height: 1;
            transition: all 0.3s ease;
        }

        .achievement-card:hover .achievement-number {
            color: #F25C05;
            transform: scale(1.1);
        }

        .achievement-label {
            font-size: 1.1rem;
            font-weight: 600;
            color: #666;
            margin: 0;
            transition: all 0.3s ease;
        }

        .achievement-card:hover .achievement-label {
            color: #333;
        }

        @media (max-width: 768px) {
            .stats-section {
                padding: 60px 0;
            }

            .achievement-card {
                padding: 2rem 1.5rem;
                margin-bottom: 1rem;
            }

            .achievement-icon {
                font-size: 2.5em;
            }

            .achievement-number {
                font-size: 2.5rem;
            }

            .achievement-label {
                font-size: 1rem;
            }
        }

        /* ========================================
           SECTION 1: ARRANGE A CALL - MODERN DESIGN
           ======================================== */
        .arrange-call-modern {
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            position: relative;
            overflow: hidden;
            padding: 80px 0;
        }

        .arrange-call-modern::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: url('data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 320"><path fill="%23ffffff" fill-opacity="0.05" d="M0,96L48,112C96,128,192,160,288,160C384,160,480,128,576,112C672,96,768,96,864,112C960,128,1056,160,1152,160C1248,160,1344,128,1392,112L1440,96L1440,320L1392,320C1344,320,1248,320,1152,320C1056,320,960,320,864,320C768,320,672,320,576,320C480,320,384,320,288,320C192,320,96,320,48,320L0,320Z"></path></svg>');
            background-repeat: no-repeat;
            background-position: bottom;
            background-size: cover;
            opacity: 0.8;
        }

        /* Left and Right Deep Orange Blur Effect */
        .arrange-call-modern::after {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background:
                linear-gradient(to right, rgba(242, 92, 5, 0.9) 0%, rgba(242, 92, 5, 0.6) 10%, transparent 25%),
                linear-gradient(to left, rgba(242, 92, 5, 0.9) 0%, rgba(242, 92, 5, 0.6) 10%, transparent 25%);
            backdrop-filter: blur(15px);
            filter: blur(8px);
            pointer-events: none;
            z-index: 1;
        }

        .arrange-call-modern .container {
            position: relative;
            z-index: 2;
        }

        /* Overlay Shape Image - Full Width Edge to Edge */
        .arrange-shape-overlay {
            position: absolute;
            left: 0;
            bottom: 0;
            width: 100%;
            height: auto;
            z-index: 3;
            pointer-events: none;
        }

        /* Overlay Shape Image - Right Side */
        .arrange-shape-overlay-right {
            position: absolute;
            right: 0;
            top: 0;
            max-width: 100%;
            height: 100%;
            z-index: 10;
            pointer-events: none;
        }

        .call-image-wrapper {
            position: relative;
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 20px;
        }

        .call-ceo-image {
            width: 280px;
            height: 280px;
            border-radius: 50%;
            object-fit: cover;
            border: 8px solid rgba(255, 255, 255, 0.3);
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
            position: relative;
            z-index: 2;
        }

        .call-image-wrapper::before {
            content: '';
            position: absolute;
            width: 320px;
            height: 320px;
            border-radius: 50%;
            border: 2px dashed rgba(255, 255, 255, 0.4);
            animation: rotate 20s linear infinite;
        }

        @keyframes rotate {
            from {
                transform: rotate(0deg);
            }
            to {
                transform: rotate(360deg);
            }
        }

        .call-badge {
            position: absolute;
            bottom: 30px;
            right: 10%;
            background: white;
            color: #F25C05;
            padding: 12px 20px;
            border-radius: 50px;
            font-weight: 700;
            font-size: 0.9rem;
            box-shadow: 0 8px 20px rgba(0, 0, 0, 0.2);
            z-index: 3;
            animation: pulse-badge 2s ease-in-out infinite;
        }

        @keyframes pulse-badge {
            0%, 100% {
                transform: scale(1);
            }
            50% {
                transform: scale(1.05);
            }
        }

        .call-content-card {
            background: rgba(255, 255, 255, 0.95);
            backdrop-filter: blur(10px);
            border-radius: 20px;
            padding: 40px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.2);
        }

        .call-section-title {
            color: #333;
            font-size: 2.5rem;
            font-weight: 800;
            margin-bottom: 1rem;
            line-height: 1.2;
        }

        .call-section-title::after {
            content: '';
            display: block;
            width: 80px;
            height: 4px;
            background: linear-gradient(90deg, #F25C05, #ff8534);
            margin-top: 15px;
            border-radius: 2px;
        }

        .call-subheading {
            color: #F25C05;
            font-size: 1.2rem;
            font-weight: 600;
            margin-bottom: 1rem;
        }

        .call-description {
            color: #666;
            font-size: 1.05rem;
            line-height: 1.8;
            margin-bottom: 1.5rem;
        }

        .call-info-badge {
            background: linear-gradient(135deg, #FFF5F0 0%, #FFE8DC 100%);
            border-left: 4px solid #F25C05;
            padding: 15px 20px;
            border-radius: 10px;
            margin-bottom: 1.5rem;
            color: #333;
            font-weight: 600;
        }

        /* ========================================
           SECTION 2: CEO GUARANTEE - PREMIUM DESIGN
           ======================================== */
        .ceo-guarantee-section {
            background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
            position: relative;
            padding: 80px 0;
        }

        .ceo-guarantee-section::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background-image: radial-gradient(circle at 20% 50%, rgba(242, 92, 5, 0.03) 0%, transparent 50%),
                              radial-gradient(circle at 80% 80%, rgba(242, 92, 5, 0.03) 0%, transparent 50%);
        }

        .guarantee-premium-card {
            position: relative;
            background: white;
            border-radius: 25px;
            padding: 50px;
            box-shadow: 0 -8px 30px rgba(242, 92, 5, 0.15),
                        0 8px 40px rgba(0, 0, 0, 0.12),
                        0 15px 70px rgba(0, 0, 0, 0.08);
            border: 1px solid rgba(242, 92, 5, 0.1);
            overflow: visible;
        }

        .guarantee-badge-seal {
            position: absolute;
            top: -15px;
            right: 40px;
            width: 120px;
            height: 120px;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            flex-direction: column;
            color: white;
            font-weight: 800;
            box-shadow: 0 10px 30px rgba(242, 92, 5, 0.4);
            border: 5px solid white;
            z-index: 100;
            animation: bounce-seal 3s ease-in-out infinite;
        }

        @keyframes bounce-seal {
            0%, 100% {
                transform: translateY(0);
            }
            50% {
                transform: translateY(-10px);
            }
        }

        .guarantee-badge-seal .badge-text-top {
            font-size: 0.85rem;
            line-height: 1;
        }

        .guarantee-badge-seal .badge-text-main {
            font-size: 1.1rem;
            line-height: 1;
            margin: 5px 0;
        }

        .guarantee-badge-seal .badge-text-bottom {
            font-size: 0.65rem;
            line-height: 1;
        }

        .guarantee-quote-mark {
            font-size: 80px;
            color: rgba(242, 92, 5, 0.1);
            line-height: 0;
            margin-bottom: 20px;
            font-family: Georgia, serif;
        }

        .guarantee-main-title {
            color: #333;
            font-size: 2.2rem;
            font-weight: 800;
            margin-bottom: 1.5rem;
            margin-top: 15px;
        }

        .guarantee-highlight-box {
            background: linear-gradient(135deg, #FFF5F0 0%, #FFE8DC 100%);
            border: 2px solid #F25C05;
            border-radius: 15px;
            padding: 25px;
            margin: 25px 0;
            text-align: center;
        }

        .guarantee-highlight-box h4 {
            color: #F25C05;
            font-size: 1.8rem;
            font-weight: 800;
            margin: 0;
        }

        .guarantee-text {
            color: #666;
            font-size: 1.1rem;
            line-height: 1.9;
            margin-bottom: 1.2rem;
        }

        .guarantee-text-bold {
            color: #333;
            font-size: 1.15rem;
            font-weight: 700;
            line-height: 1.9;
            margin-bottom: 1.2rem;
        }

        .guarantee-signature-section {
            margin-top: 40px;
            padding-top: 30px;
            border-top: 2px solid #f0f0f0;
        }

        .guarantee-signature-img {
            width: 180px;
            margin-bottom: 15px;
        }

        .guarantee-ceo-name {
            color: #F25C05;
            font-weight: 700;
            font-size: 1.1rem;
            text-decoration: none;
            transition: all 0.3s ease;
        }

        .guarantee-ceo-name:hover {
            color: #ff8534;
            text-decoration: underline;
        }

        /* ========================================
           ENTERPRISE READY SECTION - CLEAN DESIGN
           ======================================== */
        .enterprise-ready-section {
            background: #f8f9fa;
            padding: 60px 0;
        }

        .enterprise-card {
            background: white;
            border-radius: 15px;
            overflow: hidden;
            box-shadow: 0 5px 15px rgba(0, 0, 0, 0.08);
            transition: all 0.3s ease;
            height: 100%;
            display: flex;
            flex-direction: column;
        }

        .enterprise-card:hover {
            transform: translateY(-8px);
            box-shadow: 0 15px 35px rgba(242, 92, 5, 0.2);
        }

        .enterprise-card-image {
            width: 100%;
            height: 200px;
            background: #f8f9fa;
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 20px;
        }

        .enterprise-card-image img {
            max-width: 100%;
            max-height: 100%;
            object-fit: contain;
        }

        .enterprise-card-body {
            padding: 25px;
            flex: 1;
            display: flex;
            flex-direction: column;
        }

        .enterprise-card-title {
            color: #333;
            font-size: 1.3rem;
            font-weight: 700;
            margin-bottom: 12px;
        }

        .enterprise-card-text {
            color: #666;
            font-size: 0.95rem;
            line-height: 1.6;
            margin-bottom: 20px;
            flex: 1;
        }

        .enterprise-card-link {
            color: #F25C05;
            font-weight: 600;
            text-decoration: none;
            display: inline-flex;
            align-items: center;
            gap: 8px;
            transition: all 0.3s ease;
        }

        .enterprise-card-link:hover {
            color: #ff8534;
            gap: 12px;
        }

        .enterprise-card-link i {
            font-size: 0.9rem;
        }

        /* ========================================
           RESPONSIVE STYLES
           ======================================== */
        @media (max-width: 991px) {
            .arrange-call-modern {
                padding: 60px 0;
            }

            .call-image-wrapper {
                margin-bottom: 30px;
            }

            .call-ceo-image {
                width: 220px;
                height: 220px;
            }

            .call-image-wrapper::before {
                width: 260px;
                height: 260px;
            }

            .call-badge {
                bottom: 20px;
                right: 15%;
            }

            .call-content-card {
                padding: 30px;
            }

            .call-section-title {
                font-size: 2rem;
            }

            .guarantee-premium-card {
                padding: 35px 25px;
            }

            .guarantee-badge-seal {
                width: 100px;
                height: 100px;
                right: 20px;
            }

            .guarantee-badge-seal .badge-text-top {
                font-size: 0.75rem;
            }

            .guarantee-badge-seal .badge-text-main {
                font-size: 0.95rem;
            }

            .guarantee-badge-seal .badge-text-bottom {
                font-size: 0.6rem;
            }

            .guarantee-main-title {
                font-size: 1.8rem;
                margin-top: 15px;
            }

            .enterprise-main-title {
                font-size: 2.2rem;
            }
        }

        @media (max-width: 767px) {
            .arrange-call-modern {
                padding: 50px 0;
            }

            .call-section-title {
                font-size: 1.8rem;
            }

            .call-subheading {
                font-size: 1.1rem;
            }

            .call-description {
                font-size: 1rem;
            }

            .ceo-guarantee-section {
                padding: 50px 0 30px 0;
            }

            .guarantee-premium-card {
                padding: 30px 20px;
            }

            .guarantee-badge-seal {
                width: 90px;
                height: 90px;
                left: 50%;
                transform: translateX(-50%);
                top: -10px;
            }

            .guarantee-badge-seal .badge-text-top {
                font-size: 0.7rem;
            }

            .guarantee-badge-seal .badge-text-main {
                font-size: 0.9rem;
            }

            .guarantee-badge-seal .badge-text-bottom {
                font-size: 0.55rem;
            }

            .guarantee-main-title {
                font-size: 1.6rem;
                margin-top: 70px;
            }

            .guarantee-highlight-box h4 {
                font-size: 1.5rem;
            }

            .guarantee-text,
            .guarantee-text-bold {
                font-size: 1rem;
            }

            .enterprise-main-title {
                font-size: 1.9rem;
            }

            .enterprise-subtitle {
                font-size: 1.1rem;
            }

            .certificate-card {
                margin-bottom: 20px;
            }
        }

        /* Glassmorphic Navbar Styles */
        .navbar-container {
            padding: 15px 20px;
            position: sticky;
            top: 0;
            z-index: 10;
        }

        .navbar-glass {
            background: rgba(255, 255, 255, 0.85) !important;
            backdrop-filter: blur(10px);
            -webkit-backdrop-filter: blur(10px);
            border: 1px solid rgba(255, 255, 255, 0.3);
            box-shadow: 0 8px 32px 0 rgba(242, 92, 5, 0.15);
            border-radius: 20px;
            padding: 15px 25px;
            transition: all 0.3s ease;
        }

        .navbar-glass:hover {
            box-shadow: 0 12px 40px 0 rgba(242, 92, 5, 0.25);
        }

        .navbar-inner {
            display: flex;
            align-items: center;
            justify-content: space-between;
        }

        .logo-wrapper {
            transition: transform 0.3s ease;
        }

        .logo-wrapper:hover {
            transform: scale(1.05);
        }

        .navbar-logo {
            height: 50px;
            width: auto;
        }

        .navbar-center {
            flex: 1;
            display: flex;
            justify-content: center;
            align-items: center;
        }

        .contact-badge {
            background: transparent;
            color: #F25C05;
            padding: 10px 20px;
            text-decoration: none;
            display: inline-flex;
            align-items: center;
            gap: 8px;
            font-weight: 600;
            transition: all 0.3s ease;
        }

        .contact-badge:hover {
            color: #F25C05;
            text-decoration: none;
        }

        .contact-icon {
            font-size: 1.2rem;
            color: #F25C05;
            animation: ring 2s ease-in-out infinite;
        }

        @keyframes ring {
            0%, 100% {
                transform: rotate(0deg);
            }
            10%, 30% {
                transform: rotate(-10deg);
            }
            20%, 40% {
                transform: rotate(10deg);
            }
        }

        .contact-text {
            font-size: 1rem;
            letter-spacing: 0.5px;
        }

        .glass-toggler {
            border: 2px solid #F25C05;
            border-radius: 8px;
            padding: 5px 8px;
            background: rgba(242, 92, 5, 0.1);
            transition: all 0.3s ease;
        }

        .glass-toggler:focus {
            box-shadow: 0 0 0 0.25rem rgba(242, 92, 5, 0.25);
        }

        .toggler-line {
            display: block;
            width: 20px;
            height: 2px;
            background-color: #F25C05;
            margin: 4px 0;
            border-radius: 2px;
            transition: all 0.3s ease;
        }

        .nav-links-wrapper {
            display: flex;
            align-items: center;
            gap: 5px;
        }

        .nav-link-glass {
            color: #333 !important;
            font-weight: 600;
            padding: 10px 18px !important;
            border-radius: 12px;
            transition: all 0.3s ease;
            position: relative;
            overflow: hidden;
        }

        .nav-link-glass::before {
            content: '';
            position: absolute;
            top: 0;
            left: -100%;
            width: 100%;
            height: 100%;
            background: linear-gradient(90deg, transparent, rgba(242, 92, 5, 0.2), transparent);
            transition: left 0.5s ease;
        }

        .nav-link-glass:hover::before {
            left: 100%;
        }

        .nav-link-glass:hover {
            color: #F25C05 !important;
            background: rgba(242, 92, 5, 0.1);
            transform: translateY(-2px);
        }

        .nav-text {
            position: relative;
            z-index: 1;
        }

        .auth-buttons-wrapper {
            display: flex;
            gap: 10px;
            align-items: center;
            margin-left: 15px;
        }

        .dropdown-menu-glass {
            background: rgba(255, 255, 255, 0.95);
            backdrop-filter: blur(10px);
            -webkit-backdrop-filter: blur(10px);
            border: 1px solid rgba(242, 92, 5, 0.2);
            border-radius: 15px;
            box-shadow: 0 8px 32px 0 rgba(242, 92, 5, 0.2);
            padding: 10px;
            margin-top: 10px;
        }

        .dropdown-item-glass {
            color: #333;
            padding: 10px 15px;
            border-radius: 10px;
            transition: all 0.3s ease;
            font-weight: 500;
        }

        .dropdown-item-glass:hover {
            background: rgba(242, 92, 5, 0.1);
            color: #F25C05;
            transform: translateX(5px);
        }

        .dropdown-divider-glass {
            border-top: 1px solid rgba(242, 92, 5, 0.2);
            margin: 8px 0;
        }

        /* Responsive Navbar Styles */
        @media (max-width: 991px) {
            .navbar-inner {
                display: flex;
                flex-wrap: nowrap;
                justify-content: space-between;
                align-items: center;
            }

            .logo-wrapper {
                order: 1;
                flex: 0 0 auto;
            }

            .navbar-center {
                order: 2;
                flex: 1;
                justify-content: center;
                margin: 0;
            }

            .glass-toggler {
                order: 3;
                flex: 0 0 auto;
                margin-left: auto;
            }

            .contact-badge {
                justify-content: center;
                text-align: center;
            }

            .navbar-collapse {
                order: 4;
                width: 100%;
                margin-top: 15px;
            }

            .nav-links-wrapper {
                flex-direction: column;
                width: 100%;
                margin-top: 15px;
            }

            .nav-link-glass {
                width: 100%;
                text-align: center;
            }

            .auth-buttons-wrapper {
                flex-direction: column;
                width: 100%;
                margin-left: 0;
                margin-top: 10px;
            }

            .button,
            .button-outline {
                width: 100%;
                text-align: center;
                justify-content: center;
            }
        }

        @media (max-width: 768px) {
            .navbar-logo {
                height: 40px;
            }

            .contact-badge {
                padding: 8px 15px;
                font-size: 0.9rem;
            }

            .navbar-glass {
                padding: 12px 15px;
            }
        }

        @media (max-width: 576px) {
            .navbar-logo {
                height: 35px;
            }

            .contact-text {
                font-size: 0.85rem;
            }

            .contact-badge {
                padding: 6px 12px;
            }
        }

        /* Button Colors and Animations from styles.css */
        .button {
            box-shadow: 0 10px 20px rgba(0, 0, 0, .2);
            padding-block: 0.5rem;
            padding-inline: 1.25rem;
            background-color: #f25c05;
            border-radius: 9999px;
            display: flex;
            align-items: center;
            justify-content: center;
            color: #fff;
            gap: 10px;
            font-weight: 700;
            border: 3px solid #ffffff4d;
            outline: 0;
            overflow: hidden;
            font-size: 15px;
            position: relative;
            transition: .3s ease-in-out;
            cursor: pointer;
            text-decoration: none;
        }

        .button:hover {
            text-decoration: none;
            color: #fff;
        }

        .button-outline {
            box-shadow: 0 10px 20px rgba(0, 0, 0, .1);
            padding-block: 0.5rem;
            padding-inline: 1.25rem;
            background-color: transparent;
            border-radius: 9999px;
            display: flex;
            align-items: center;
            justify-content: center;
            color: #f25c05;
            gap: 10px;
            font-weight: 700;
            border: 3px solid #f25c05;
            outline: 0;
            overflow: hidden;
            font-size: 15px;
            position: relative;
            transition: .3s ease-in-out;
            cursor: pointer;
            text-decoration: none;
        }

        .button-outline:hover {
            background-color: #f25c05;
            color: #fff;
            transform: scale(1.05);
            border-color: #f25c05;
            text-decoration: none;
        }

        .button-outline::before {
            content: "";
            position: absolute;
            width: 100px;
            height: 100%;
            background-image: linear-gradient(120deg, rgba(242, 92, 5, 0) 30%, rgba(242, 92, 5, .3), rgba(242, 92, 5, 0) 70%);
            top: 0;
            left: -100px;
            opacity: .6;
            animation: 1.5s ease-out infinite shine;
        }

        .icon {
            width: 24px;
            height: 24px;
            transition: .3s ease-in-out;
        }

        .button:hover {
            transform: scale(1.05);
            border-color: #fff9;
        }

        .button .icon {
            transform: translate(4px);
        }

        .button::before {
            content: "";
            position: absolute;
            width: 100px;
            height: 100%;
            background-image: linear-gradient(120deg, rgba(255, 255, 255, 0) 30%, rgba(255, 255, 255, .8), rgba(255, 255, 255, 0) 70%);
            top: 0;
            left: -100px;
            opacity: .6;
            animation: 1.5s ease-out infinite shine;
        }

        @keyframes shine {
            0% {
                left: -100px;
            }

            60%,
            to {
                left: 100%;
            }
        }
    </style>
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- Hero Section -->
    <section class="hero-section">
        <!-- Decorative Shapes -->
        <img src="<?= base_url('assets/images/heroShape1_2.png'); ?>" alt="" class="hero-shape-left">
        <img src="<?= base_url('assets/images/heroShape1_1.png'); ?>" alt="" class="hero-shape-right">

        <div class="container">
            <div class="row align-items-center">
                <!-- Left Column - Content -->
                <div class="col-lg-6">
                    <div class="hero-content animate-fade-in-up">
                        <div class="hero-tagline">
                            <i class="fas fa-bolt"></i>
                            Everything You Need To Create A Website
                        </div>
                        <h1 class="hero-title">Business Innovation With IT Services Expertise</h1>

                        <!-- Image Slideshow - Shows on mobile between title and features -->
                        <div class="hero-image-container hero-image-mobile">
                            <div class="hero-image-slideshow">
                                <?php if (!empty($images)): ?>
                                    <?php foreach ($images as $index => $image): ?>
                                        <img src="<?= base_url('uploads/' . $image['image_name']); ?>"
                                             alt="Hero Image <?= $index + 1; ?>"
                                             class="hero-person-image img-fluid <?= ($index == 0) ? 'active' : ''; ?>">
                                    <?php endforeach; ?>
                                <?php else: ?>
                                    <img src="<?= base_url('assets/images/hero-person.png'); ?>"
                                         alt="Hero Image"
                                         class="hero-person-image img-fluid active">
                                <?php endif; ?>
                            </div>
                        </div>

                        <div class="hero-features">
                            <div class="hero-feature">
                                <i class="fas fa-check-circle"></i>
                                <span>Deployment and Support</span>
                            </div>
                            <div class="hero-feature">
                                <i class="fas fa-check-circle"></i>
                                <span>Flexibility and Adaptability</span>
                            </div>
                            <div class="hero-feature">
                                <i class="fas fa-check-circle"></i>
                                <span>Discovery and Analysis</span>
                            </div>
                            <div class="hero-feature">
                                <i class="fas fa-check-circle"></i>
                                <span>Competitive Advantage</span>
                            </div>
                        </div>

                        <div class="hero-buttons">
                            <a href="tel:+918787388949" class="hero-btn-primary">
                                GET STARTED
                                <i class="fas fa-arrow-right"></i>
                            </a>
                        </div>
                    </div>
                </div>

                <!-- Right Column - Image Slideshow for Desktop -->
                <div class="col-lg-6">
                    <div class="hero-image-container hero-image-desktop">
                        <div class="hero-image-slideshow">
                            <?php if (!empty($images)): ?>
                                <?php foreach ($images as $index => $image): ?>
                                    <img src="<?= base_url('uploads/' . $image['image_name']); ?>"
                                         alt="Hero Image <?= $index + 1; ?>"
                                         class="hero-person-image img-fluid <?= ($index == 0) ? 'active' : ''; ?>">
                                <?php endforeach; ?>
                            <?php else: ?>
                                <img src="<?= base_url('assets/images/hero-person.png'); ?>"
                                     alt="Hero Image"
                                     class="hero-person-image img-fluid active">
                            <?php endif; ?>
                        </div>

                        <!-- Floating Badges -->
                        <div class="floating-badge badge-solution">
                            <i class="fas fa-lightbulb"></i> Solution
                        </div>
                        <div class="floating-badge badge-technology">
                            <i class="fas fa-laptop-code"></i> Technology
                        </div>
                        <div class="floating-badge badge-innovation">
                            <i class="fas fa-rocket"></i> Innovation
                        </div>
                        <div class="floating-badge badge-quality">
                            <i class="fas fa-code"></i> Quality Code
                        </div>
                    </div>
                </div>
            </div>

            <!-- Review Badges - New Row -->
            <div class="row">
                <div class="col-12">
                    <div class="hero-reviews">
                        <div class="review-item">
                            <div class="review-logo trustpilot-logo">
                                <i class="fas fa-star"></i>
                                <span>Trustpilot</span>
                            </div>
                            <div class="review-avatars">
                                <img src="<?= base_url('assets/images/profileShape1_1.png'); ?>" alt="Customers">
                            </div>
                            <div class="review-details">
                                <div class="review-stars">
                                    <i class="fas fa-star"></i>
                                    <i class="fas fa-star"></i>
                                    <i class="fas fa-star"></i>
                                </div>
                                <div class="review-count">1658+ reviews</div>
                            </div>
                        </div>

                        <div class="review-item">
                            <div class="review-logo google-logo">
                                <i class="fab fa-google"></i>
                                <span>Google</span>
                            </div>
                            <div class="review-avatars">
                                <img src="<?= base_url('assets/images/profileShape1_1.png'); ?>" alt="Customers">
                            </div>
                            <div class="review-details">
                                <div class="review-stars">
                                    <i class="fas fa-star"></i>
                                    <i class="fas fa-star"></i>
                                    <i class="fas fa-star"></i>
                                </div>
                                <div class="review-count">457+ reviews</div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- Scrolling Software Keywords Banner -->
    <div class="marquee-section">
        <div class="marquee-content">
            <!-- First set of items -->
            <span class="marquee-item"><span class="marquee-star">⭐</span> Web Development</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Mobile Apps</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Cloud Solutions</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> API Integration</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> UI/UX Design</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> E-commerce</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Custom Software</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Database Design</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Digital Marketing</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> SEO Optimization</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Responsive Design</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Full Stack</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> DevOps</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Cybersecurity</span>
            <!-- Duplicate set for seamless loop -->
            <span class="marquee-item"><span class="marquee-star">⭐</span> Web Development</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Mobile Apps</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Cloud Solutions</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> API Integration</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> UI/UX Design</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> E-commerce</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Custom Software</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Database Design</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Digital Marketing</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> SEO Optimization</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Responsive Design</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Full Stack</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> DevOps</span>
            <span class="marquee-item"><span class="marquee-star">⭐</span> Cybersecurity</span>
        </div>
    </div>

    <!-- Our Services Section - Redesigned -->
    <section id="services" class="py-5">
        <div class="container">
            <h2 class="section-title">Our Services</h2>
            <p class="section-subtitle">We offer comprehensive software development services tailored to meet your business needs</p>

            <div class="row g-4">
                <!-- Mobile App Development -->
                <div class="col-md-6 col-lg-4">
                    <div class="service-card">
                        <div class="service-icon">
                            <i class="fas fa-mobile-alt"></i>
                        </div>
                        <h3 class="service-title">Mobile App Development</h3>
                        <p class="service-description">Build high-quality iOS and Android applications with Flutter, React Native, and native technologies.</p>
                        <a href="#" class="service-btn">
                            Learn More <i class="fas fa-arrow-right"></i>
                        </a>
                    </div>
                </div>

                <!-- Web Development -->
                <div class="col-md-6 col-lg-4">
                    <div class="service-card">
                        <div class="service-icon">
                            <i class="fas fa-laptop-code"></i>
                        </div>
                        <h3 class="service-title">Web Development</h3>
                        <p class="service-description">Create responsive, scalable web applications using modern frameworks like React, Angular, and Laravel.</p>
                        <a href="#" class="service-btn">
                            Learn More <i class="fas fa-arrow-right"></i>
                        </a>
                    </div>
                </div>

                <!-- Desktop Development -->
                <div class="col-md-6 col-lg-4">
                    <div class="service-card">
                        <div class="service-icon">
                            <i class="fas fa-desktop"></i>
                        </div>
                        <h3 class="service-title">Desktop Development</h3>
                        <p class="service-description">Develop powerful desktop applications for Windows, macOS, and Linux with cutting-edge technologies.</p>
                        <a href="#" class="service-btn">
                            Learn More <i class="fas fa-arrow-right"></i>
                        </a>
                    </div>
                </div>

                <!-- UI/UX Design -->
                <div class="col-md-6 col-lg-4">
                    <div class="service-card">
                        <div class="service-icon">
                            <i class="fas fa-palette"></i>
                        </div>
                        <h3 class="service-title">UI/UX Design</h3>
                        <p class="service-description">Design beautiful, intuitive user interfaces that provide exceptional user experiences and engagement.</p>
                        <a href="#" class="service-btn">
                            Learn More <i class="fas fa-arrow-right"></i>
                        </a>
                    </div>
                </div>

                <!-- Cloud Solutions -->
                <div class="col-md-6 col-lg-4">
                    <div class="service-card">
                        <div class="service-icon">
                            <i class="fas fa-cloud"></i>
                        </div>
                        <h3 class="service-title">Cloud Solutions</h3>
                        <p class="service-description">Deploy and manage applications on AWS, Azure, and Google Cloud with optimal performance and scalability.</p>
                        <a href="#" class="service-btn">
                            Learn More <i class="fas fa-arrow-right"></i>
                        </a>
                    </div>
                </div>

                <!-- AI/ML Solutions -->
                <div class="col-md-6 col-lg-4">
                    <div class="service-card">
                        <div class="service-icon">
                            <i class="fas fa-brain"></i>
                        </div>
                        <h3 class="service-title">AI/ML Solutions</h3>
                        <p class="service-description">Integrate artificial intelligence and machine learning to automate processes and gain valuable insights.</p>
                        <a href="#" class="service-btn">
                            Learn More <i class="fas fa-arrow-right"></i>
                        </a>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- Trusted by Leading Brands Section -->
    <section class="trusted-brands-section">
        <div class="container">
            <h2 class="trusted-brands-title">Trusted by <span class="highlight">Leading Brands</span></h2>
            <p class="trusted-brands-subtitle">Join thousands of businesses who trust our expertise in delivering innovative software solutions</p>

            <div class="brands-container">
                <!-- Row 1: Left to Right -->
                <div class="brand-row brand-row-1">
                    <div class="brand-badge brand-orange">Tech Mahindra</div>
                    <div class="brand-badge brand-orange">Infosys</div>
                    <div class="brand-badge brand-green">Wipro</div>
                    <div class="brand-badge brand-blue">TCS</div>
                    <div class="brand-badge brand-green">Accenture</div>
                    <div class="brand-badge brand-blue">IBM India</div>
                    <div class="brand-badge brand-purple">Microsoft India</div>
                    <!-- Duplicate for seamless loop -->
                    <div class="brand-badge brand-orange">Tech Mahindra</div>
                    <div class="brand-badge brand-orange">Infosys</div>
                    <div class="brand-badge brand-green">Wipro</div>
                    <div class="brand-badge brand-blue">TCS</div>
                    <div class="brand-badge brand-green">Accenture</div>
                    <div class="brand-badge brand-blue">IBM India</div>
                    <div class="brand-badge brand-purple">Microsoft India</div>
                </div>

                <!-- Row 2: Right to Left -->
                <div class="brand-row brand-row-2">
                    <div class="brand-badge brand-green">Google India</div>
                    <div class="brand-badge brand-purple">Adobe India</div>
                    <div class="brand-badge brand-blue">Intel India</div>
                    <div class="brand-badge brand-blue">Cognizant</div>
                    <div class="brand-badge brand-blue">Capgemini</div>
                    <div class="brand-badge brand-green">HCL Technologies</div>
                    <div class="brand-badge brand-orange">Oracle India</div>
                    <!-- Duplicate for seamless loop -->
                    <div class="brand-badge brand-green">Google India</div>
                    <div class="brand-badge brand-purple">Adobe India</div>
                    <div class="brand-badge brand-blue">Intel India</div>
                    <div class="brand-badge brand-blue">Cognizant</div>
                    <div class="brand-badge brand-blue">Capgemini</div>
                    <div class="brand-badge brand-green">HCL Technologies</div>
                    <div class="brand-badge brand-orange">Oracle India</div>
                </div>

                <!-- Row 3: Left to Right -->
                <div class="brand-row brand-row-3">
                    <div class="brand-badge brand-blue">SAP India</div>
                    <div class="brand-badge brand-orange">Flipkart</div>
                    <div class="brand-badge brand-orange">Amazon India</div>
                    <div class="brand-badge brand-green">Paytm</div>
                    <div class="brand-badge brand-purple">PhonePe</div>
                    <div class="brand-badge brand-green">Zomato</div>
                    <div class="brand-badge brand-orange">Swiggy</div>
                    <!-- Duplicate for seamless loop -->
                    <div class="brand-badge brand-blue">SAP India</div>
                    <div class="brand-badge brand-orange">Flipkart</div>
                    <div class="brand-badge brand-orange">Amazon India</div>
                    <div class="brand-badge brand-green">Paytm</div>
                    <div class="brand-badge brand-purple">PhonePe</div>
                    <div class="brand-badge brand-green">Zomato</div>
                    <div class="brand-badge brand-orange">Swiggy</div>
                </div>

                <!-- Row 4: Right to Left -->
                <div class="brand-row brand-row-4">
                    <div class="brand-badge brand-green">Ola</div>
                    <div class="brand-badge brand-blue">Uber India</div>
                    <div class="brand-badge brand-blue">MakeMyTrip</div>
                    <div class="brand-badge brand-purple">BookMyShow</div>
                    <div class="brand-badge brand-blue">HDFC Bank</div>
                    <div class="brand-badge brand-blue">ICICI Bank</div>
                    <div class="brand-badge brand-blue">Axis Bank</div>
                    <!-- Duplicate for seamless loop -->
                    <div class="brand-badge brand-green">Ola</div>
                    <div class="brand-badge brand-blue">Uber India</div>
                    <div class="brand-badge brand-blue">MakeMyTrip</div>
                    <div class="brand-badge brand-purple">BookMyShow</div>
                    <div class="brand-badge brand-blue">HDFC Bank</div>
                    <div class="brand-badge brand-blue">ICICI Bank</div>
                    <div class="brand-badge brand-blue">Axis Bank</div>
                </div>
            </div>
        </div>
    </section>

    <!-- Why Choose Us Section -->
    <section class="why-choose-section">
        <div class="container">
            <h2 class="section-title">Why Choose Arknox?</h2>
            <p class="section-subtitle">We deliver excellence through expertise, dedication, and innovation</p>

            <div class="row g-4">
                <!-- Expert Team -->
                <div class="col-md-6 col-lg-3">
                    <div class="why-card">
                        <div class="why-icon">
                            <i class="fas fa-users-cog"></i>
                        </div>
                        <h3 class="why-title">Expert Team</h3>
                        <p class="why-text">Skilled developers with years of experience in cutting-edge technologies and best practices.</p>
                    </div>
                </div>

                <!-- On-Time Delivery -->
                <div class="col-md-6 col-lg-3">
                    <div class="why-card">
                        <div class="why-icon">
                            <i class="fas fa-clock"></i>
                        </div>
                        <h3 class="why-title">On-Time Delivery</h3>
                        <p class="why-text">We value your time and ensure project delivery within agreed timelines without compromising quality.</p>
                    </div>
                </div>

                <!-- 24/7 Support -->
                <div class="col-md-6 col-lg-3">
                    <div class="why-card">
                        <div class="why-icon">
                            <i class="fas fa-headset"></i>
                        </div>
                        <h3 class="why-title">24/7 Support</h3>
                        <p class="why-text">Round-the-clock support and maintenance to keep your applications running smoothly at all times.</p>
                    </div>
                </div>

                <!-- Quality Assurance -->
                <div class="col-md-6 col-lg-3">
                    <div class="why-card">
                        <div class="why-icon">
                            <i class="fas fa-shield-alt"></i>
                        </div>
                        <h3 class="why-title">Quality Assurance</h3>
                        <p class="why-text">Rigorous testing and quality checks ensure robust, secure, and bug-free software solutions.</p>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- Process We Follow - Vertical Timeline -->
    <section class="process-timeline-section py-5">
        <div class="container">
            <div class="text-center mb-5">
                <h2 class="section-title">Process We Follow</h2>
                <p class="section-subtitle">ArKnox Technology welcomes you to embark on a smooth journey of concept to code. We follow a detailed software development process to ensure transparency and successful delivery of solutions.</p>
            </div>

            <div class="row justify-content-center">
                <div class="col-lg-10">
                    <div class="timeline">
                        <!-- Step 1 -->
                        <div class="timeline-item timeline-left">
                            <div class="timeline-content">
                                <div class="timeline-number">1</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-clipboard-list"></i>
                                </div>
                                <h4 class="timeline-title">Requirement Analysis</h4>
                                <p class="timeline-description">We analyze your business needs and define clear objectives</p>
                            </div>
                        </div>

                        <!-- Step 2 -->
                        <div class="timeline-item timeline-right">
                            <div class="timeline-content">
                                <div class="timeline-number">2</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-tasks"></i>
                                </div>
                                <h4 class="timeline-title">Project Planning</h4>
                                <p class="timeline-description">Create detailed roadmap with timeline and milestones</p>
                            </div>
                        </div>

                        <!-- Step 3 -->
                        <div class="timeline-item timeline-left">
                            <div class="timeline-content">
                                <div class="timeline-number">3</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-users"></i>
                                </div>
                                <h4 class="timeline-title">Resource Allocation</h4>
                                <p class="timeline-description">Assign the right team with required expertise</p>
                            </div>
                        </div>

                        <!-- Step 4 -->
                        <div class="timeline-item timeline-right">
                            <div class="timeline-content">
                                <div class="timeline-number">4</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-code"></i>
                                </div>
                                <h4 class="timeline-title">Sprint Wise Development</h4>
                                <p class="timeline-description">Agile development with regular updates and reviews</p>
                            </div>
                        </div>

                        <!-- Step 5 -->
                        <div class="timeline-item timeline-left">
                            <div class="timeline-content">
                                <div class="timeline-number">5</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-bug"></i>
                                </div>
                                <h4 class="timeline-title">Testing & Bug Fixation</h4>
                                <p class="timeline-description">Rigorous quality assurance and testing</p>
                            </div>
                        </div>

                        <!-- Step 6 -->
                        <div class="timeline-item timeline-right">
                            <div class="timeline-content">
                                <div class="timeline-number">6</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-rocket"></i>
                                </div>
                                <h4 class="timeline-title">Deployment & UAT</h4>
                                <p class="timeline-description">Smooth deployment and user acceptance testing</p>
                            </div>
                        </div>

                        <!-- Step 7 -->
                        <div class="timeline-item timeline-left">
                            <div class="timeline-content">
                                <div class="timeline-number">7</div>
                                <div class="timeline-icon">
                                    <i class="fas fa-headset"></i>
                                </div>
                                <h4 class="timeline-title">Support & Assistance</h4>
                                <p class="timeline-description">Ongoing support and maintenance services</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Let's Discuss Your Project Button -->
            <div class="d-flex justify-content-center mt-5">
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
    </section>

    <!-- Technologies Section - Improved Grid -->
    <section id="technologies" class="py-5">
        <div class="container">
            <h2 class="section-title">Technologies We Use</h2>
            <p class="section-subtitle">Leveraging the latest and most powerful technologies to build exceptional solutions</p>

            <div class="row text-center g-3">
                <!-- Technology 1 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <div style="display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center;">
                            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 448 512"
                                style="width: 1em; height: 1em; font-size: 2.5em; vertical-align: middle; fill: #F25C05;">
                                <path
                                    d="M429.5 236.3L291.7 374.1 429.5 512H272l-59.1-59.1-78.8-78.8L272 236.3H429.5zM272 0L16 256l78.8 78.8L429.5 0H272z" />
                            </svg>
                            <h5 class="mt-3">Flutter</h5>
                        </div>
                    </div>
                </div>
                <!-- Technology 2 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-java"></i>
                        <h5 class="mt-3">Java</h5>
                    </div>
                </div>
                <!-- Technology 3 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-wordpress"></i>
                        <h5 class="mt-3">WordPress</h5>
                    </div>
                </div>
                <!-- Technology 4 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fas fa-brain"></i>
                        <h5 class="mt-3">AI</h5>
                    </div>
                </div>
                <!-- Technology 5 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-swift"></i>
                        <h5 class="mt-3">Swift</h5>
                    </div>
                </div>
                <!-- Technology 6 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fas fa-code"></i>
                        <h5 class="mt-3">HTML</h5>
                    </div>
                </div>
                <!-- Technology 7 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fas fa-train"></i>
                        <h5 class="mt-3">Ruby on Rails</h5>
                    </div>
                </div>
                <!-- Technology 8 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-react"></i>
                        <h5 class="mt-3">React</h5>
                    </div>
                </div>
                <!-- Technology 9 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-js-square"></i>
                        <h5 class="mt-3">JavaScript</h5>
                    </div>
                </div>
                <!-- Technology 10 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-node-js"></i>
                        <h5 class="mt-3">Node.js</h5>
                    </div>
                </div>
                <!-- Technology 11 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-php"></i>
                        <h5 class="mt-3">PHP</h5>
                    </div>
                </div>
                <!-- Technology 12 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-python"></i>
                        <h5 class="mt-3">Python</h5>
                    </div>
                </div>
                <!-- Technology 13 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-angular"></i>
                        <h5 class="mt-3">Angular</h5>
                    </div>
                </div>
                <!-- Technology 14 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-laravel"></i>
                        <h5 class="mt-3">Laravel</h5>
                    </div>
                </div>
                <!-- Technology 15 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-docker"></i>
                        <h5 class="mt-3">Docker</h5>
                    </div>
                </div>
                <!-- Technology 16 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-aws"></i>
                        <h5 class="mt-3">AWS</h5>
                    </div>
                </div>
                <!-- Technology 17 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-vuejs"></i>
                        <h5 class="mt-3">Vue.js</h5>
                    </div>
                </div>
                <!-- Technology 18 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-git"></i>
                        <h5 class="mt-3">Git</h5>
                    </div>
                </div>
                <!-- Technology 19 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <i class="fab fa-rust"></i>
                        <h5 class="mt-3">Rust</h5>
                    </div>
                </div>
                <!-- Technology 20 -->
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="tech-card">
                        <div style="display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center;">
                            <svg style="width: 1em; height: 1em; font-size: 2.5em; fill: #F25C05;" viewBox="0 0 24 24"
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
    <section class="row_am trusted_section certification-section py-5">
        <!-- container start -->
        <div class="container">
            <div class="section_title" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="100">
                <!-- h2 -->
                <h2 class="section-title">We Are Registered & Certified By</h2>
                <!-- p -->
                <p class="section-subtitle">Trusted certifications that validate our commitment to excellence and quality standards</p>
            </div>

            <!-- certifications grid start -->
            <div class="row g-4 justify-content-center" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="200">
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="certification-card">
                        <img src="<?php echo base_url() ?>assets/images/startup-indi.jpeg" loading="lazy"
                            alt="Startup India Certified" class="img-fluid">
                    </div>
                </div>
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="certification-card">
                        <img src="<?php echo base_url() ?>assets/images/msm.jpeg" loading="lazy"
                            alt="MSME Registered" class="img-fluid">
                    </div>
                </div>
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="certification-card">
                        <img src="<?php echo base_url() ?>assets/images/gs.jpeg" loading="lazy"
                            alt="GST Registered" class="img-fluid">
                    </div>
                </div>
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="certification-card">
                        <img src="<?php echo base_url() ?>assets/images/g2.jpeg" loading="lazy"
                            alt="G2 Certified" class="img-fluid">
                    </div>
                </div>
                <div class="col-lg-2 col-md-3 col-6">
                    <div class="certification-card">
                        <img src="<?php echo base_url() ?>assets/images/is.jpeg" loading="lazy"
                            alt="ISO Certified" class="img-fluid">
                    </div>
                </div>
            </div>
            <!-- certifications grid end -->
        </div>
        <!-- container end -->
    </section>
    <!-- Trusted Section ends -->

    <!-- our Achievements -->
    <section id="stats" class="stats-section">
        <div class="container">
            <!-- Heading and Subtext -->
            <div class="text-center mb-5" data-aos="fade-up" data-aos-duration="1500">
                <h2 class="section-title">Our Achievements</h2>
                <p class="section-subtitle">Delivering excellence worldwide, and counting our success in every number.</p>
            </div>

            <!-- Statistics Row -->
            <div class="row g-4" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="200">
                <!-- Years of Business -->
                <div class="col-lg-6 col-md-6 col-6">
                    <div class="achievement-card">
                        <i class="fas fa-briefcase achievement-icon" aria-hidden="true"></i>
                        <div class="achievement-number count" data-count="3">0</div>
                        <p class="achievement-label">Years of Business</p>
                    </div>
                </div>

                <!-- Projects Delivered -->
                <div class="col-lg-6 col-md-6 col-6">
                    <div class="achievement-card">
                        <i class="fas fa-tasks achievement-icon" aria-hidden="true"></i>
                        <div class="achievement-number count" data-count="2989">0</div>
                        <p class="achievement-label">Projects Delivered</p>
                    </div>
                </div>

                <!-- Happy Customers -->
                <div class="col-lg-6 col-md-6 col-6">
                    <div class="achievement-card">
                        <i class="fas fa-smile achievement-icon" aria-hidden="true"></i>
                        <div class="achievement-number count" data-count="200">0</div>
                        <p class="achievement-label">Happy Customers</p>
                    </div>
                </div>

                <!-- Countries Served -->
                <div class="col-lg-6 col-md-6 col-6">
                    <div class="achievement-card">
                        <i class="fas fa-globe achievement-icon" aria-hidden="true"></i>
                        <div class="achievement-number count" data-count="40">0</div>
                        <p class="achievement-label">Countries Served</p>
                    </div>
                </div>
            </div>
        </div>
    </section>
    <!-- our Achievements end -->

    <!-- We Guarantee You Section -->
    <section id="guarantee-section" class="guarantee-section py-5">
        <div class="container">
            <h2 class="section-title">We Guarantee You</h2>
            <p class="section-subtitle">Our commitment to delivering exceptional software solutions with complete peace of mind</p>

            <div class="row g-4">
                <!-- Card 1: Robust & Secure Solutions -->
                <div class="col-lg-6 col-md-6 col-12">
                    <div class="guarantee-card">
                        <div class="guarantee-icon">
                            <i class="fas fa-shield-alt"></i>
                        </div>
                        <div class="guarantee-content">
                            <h4 class="guarantee-title">Robust & Secure Solutions</h4>
                            <p class="guarantee-text">We ensure to provide highly robust, secure, user-friendly, and scalable products no matter how complex your project is.</p>
                        </div>
                    </div>
                </div>

                <!-- Card 2: 15-Day Risk-Free Trial -->
                <div class="col-lg-6 col-md-6 col-12">
                    <div class="guarantee-card">
                        <div class="guarantee-icon">
                            <i class="fas fa-gift"></i>
                        </div>
                        <div class="guarantee-content">
                            <h4 class="guarantee-title">15-Day Risk-Free Trial</h4>
                            <p class="guarantee-text">We offer a 15-day risk-free trial (No payment required) so you only have to pay if you are satisfied with the developer.</p>
                        </div>
                    </div>
                </div>

                <!-- Card 3: Best Price Guarantee -->
                <div class="col-lg-6 col-md-6 col-12">
                    <div class="guarantee-card">
                        <div class="guarantee-icon">
                            <i class="fas fa-tag"></i>
                        </div>
                        <div class="guarantee-content">
                            <h4 class="guarantee-title">Best Price Guarantee</h4>
                            <p class="guarantee-text">We assure to provide the highest quality product at the most effective price.</p>
                        </div>
                    </div>
                </div>

                <!-- Card 4: On-Time Delivery -->
                <div class="col-lg-6 col-md-6 col-12">
                    <div class="guarantee-card">
                        <div class="guarantee-icon">
                            <i class="fas fa-calendar-check"></i>
                        </div>
                        <div class="guarantee-content">
                            <h4 class="guarantee-title">On-Time Delivery</h4>
                            <p class="guarantee-text">We believe in transparency and integrity at a top-notch level and guarantee on-time delivery of your application.</p>
                        </div>
                    </div>
                </div>

                <!-- Card 5: Committed to Your Growth -->
                <div class="col-lg-6 col-md-6 col-12">
                    <div class="guarantee-card">
                        <div class="guarantee-icon">
                            <i class="fas fa-rocket"></i>
                        </div>
                        <div class="guarantee-content">
                            <h4 class="guarantee-title">Committed to Your Growth</h4>
                            <p class="guarantee-text">We assure you that we will connect, create, collaborate, and stay committed to your growth.</p>
                        </div>
                    </div>
                </div>

                <!-- Card 6: 100% Project Ownership -->
                <div class="col-lg-6 col-md-6 col-12">
                    <div class="guarantee-card">
                        <div class="guarantee-icon">
                            <i class="fas fa-user-shield"></i>
                        </div>
                        <div class="guarantee-content">
                            <h4 class="guarantee-title">100% Project Ownership</h4>
                            <p class="guarantee-text">We guarantee absolute ownership of your project & ensure 100% safety and security of your information.</p>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>


    <!-- arrange a call - Modern Design -->
    <section class="arrange-call-modern">
        <!-- Overlay Shape Image - Left Bottom Corner -->
        <img src="<?php echo base_url('assets/images/arrangeShape1_1.png'); ?>" alt="" class="arrange-shape-overlay">

        <!-- Overlay Shape Image - Right Side -->
        <img src="<?php echo base_url('assets/images/testimonialShape3_1.png'); ?>" alt="" class="arrange-shape-overlay-right">

        <div class="container">
            <div class="row align-items-center">
                <!-- Left Column - CEO Image -->
                <div class="col-lg-6 col-md-12">
                    <div class="call-image-wrapper">
                        <img src="<?php echo base_url("uploads/profile_pictures/ceo-arknox.jpg"); ?>" loading="lazy"
                            alt="CEO Consultation" class="call-ceo-image">
                        <div class="call-badge">
                            <i class="fas fa-check-circle me-1"></i> Free Consultation
                        </div>
                    </div>
                </div>

                <!-- Right Column - Content Card -->
                <div class="col-lg-6 col-md-12">
                    <div class="call-content-card">
                        <h2 class="call-section-title">Arrange a Call</h2>
                        <p class="call-subheading">Expert Software Development Guidance</p>
                        <p class="call-description">
                            Do you need an expert opinion or advice for your software development? Our solution
                            architects and CTO can nudge you towards success with proven strategies and insights.
                        </p>
                        <div class="call-info-badge">
                            <i class="fas fa-clock me-2"></i> 30-Minute Free Consultation Call
                        </div>
                        <a href="tel:+918787388949" aria-label="Call +918787388949" class="button">
                            <i class="fas fa-phone-alt"></i> BOOK YOUR CALL NOW
                        </a>
                    </div>
                </div>
            </div>
        </div>
    </section>


    <!-- ceo guarantee - Premium Design -->
    <section class="ceo-guarantee-section">
        <div class="container">
            <div class="guarantee-premium-card">
                <!-- Money-Back Guarantee Badge -->
                <div class="guarantee-badge-seal">
                    <div class="badge-text-top">100%</div>
                    <div class="badge-text-main">MONEY</div>
                    <div class="badge-text-bottom">BACK</div>
                </div>

                <!-- Quote Mark -->
                <div class="guarantee-quote-mark">"</div>

                <!-- Main Title -->
                <h3 class="guarantee-main-title">MY 100% NO-RISK DOUBLE-GUARANTEE</h3>

                <!-- Highlight Box -->
                <div class="guarantee-highlight-box">
                    <h4>30-Day 100% Money-Back Guarantee</h4>
                </div>

                <!-- Content -->
                <p class="guarantee-text">
                    If you don't like Arknox over the next 30 days, I will happily refund 100% of your purchase.
                    No questions asked.
                </p>

                <p class="guarantee-text">
                    <strong>Here's why I'm offering this:</strong>
                </p>

                <p class="guarantee-text">
                    At Arknox, we guarantee top-class solutions for your website and application needs. Our team
                    of skilled professionals is dedicated to understanding your requirements and helping your
                    business grow with the right tools and strategies.
                </p>

                <p class="guarantee-text">
                    Take some time to explore how our solutions can make a real difference in your business, and
                    I'm confident you'll love the results.
                </p>

                <p class="guarantee-text-bold">
                    Thank you, and we look forward to being a part of your success!
                </p>

                <!-- Signature Section -->
                <div class="guarantee-signature-section">
                    <img src="<?php echo base_url('assets/images/signature.webp'); ?>" loading="lazy"
                        alt="CEO Signature" class="guarantee-signature-img">

                    <p class="mb-3">
                        <strong>Arknox</strong><br>
                        <a href="<?php echo base_url('ceo'); ?>" class="guarantee-ceo-name">Akash Hossain</a><br>
                        <span class="text-muted">CEO, Arknox</span>
                    </p>

                    <a href="<?php echo base_url('ceo'); ?>" class="button-outline">
                        <i class="fas fa-user-tie"></i> Learn More About Our CEO
                    </a>
                </div>
            </div>
        </div>
    </section>

    <!-- Enterprise Ready Section - Clean Modern Design -->
    <section class="enterprise-ready-section">
        <div class="container">
            <!-- Section Header -->
            <div class="text-center mb-5">
                <h2 class="section-title">Arknox is Enterprise Ready!</h2>
                <p class="section-subtitle">
                    To ensure seamless operations, security, and compliance, Arknox is GST Registered, MSME
                    Certified, ISO Certified, and recognized by Startup India.
                </p>
            </div>

            <!-- Certification Cards -->
            <div class="row g-4 mb-4">
                <!-- GST Card -->
                <div class="col-lg-6 col-md-6">
                    <div class="enterprise-card">
                        <div class="enterprise-card-image">
                            <img src="<?php echo base_url('assets/images/gs.jpeg'); ?>" alt="GST Registered">
                        </div>
                        <div class="enterprise-card-body">
                            <h4 class="enterprise-card-title">GST Registered</h4>
                            <p class="enterprise-card-text">
                                Compliant with Goods and Services Tax regulations, ensuring transparency and accountability in all business transactions.
                            </p>
                            <a href="<?php echo base_url('assets/certificates/rc_gst.pdf'); ?>" target="_blank" class="enterprise-card-link">
                                View Certificate <i class="fas fa-external-link-alt"></i>
                            </a>
                        </div>
                    </div>
                </div>

                <!-- MSME Card -->
                <div class="col-lg-6 col-md-6">
                    <div class="enterprise-card">
                        <div class="enterprise-card-image">
                            <img src="<?php echo base_url('assets/images/msm.jpeg'); ?>" alt="MSME Certified">
                        </div>
                        <div class="enterprise-card-body">
                            <h4 class="enterprise-card-title">MSME Certified</h4>
                            <p class="enterprise-card-text">
                                Recognized under the Micro, Small & Medium Enterprises category, committed to driving growth and innovation.
                            </p>
                            <a href="<?php echo base_url('assets/certificates/Print_Udyam_Registration_Certificate.pdf'); ?>" target="_blank" class="enterprise-card-link">
                                View Certificate <i class="fas fa-external-link-alt"></i>
                            </a>
                        </div>
                    </div>
                </div>

                <!-- ISO Card -->
                <div class="col-lg-6 col-md-6">
                    <div class="enterprise-card">
                        <div class="enterprise-card-image">
                            <img src="<?php echo base_url('assets/images/is.jpeg'); ?>" alt="ISO Certified">
                        </div>
                        <div class="enterprise-card-body">
                            <h4 class="enterprise-card-title">ISO 9001:2015 Certified</h4>
                            <p class="enterprise-card-text">
                                Meets global standards for information security management, ensuring the highest level of data protection.
                            </p>
                            <a href="<?php echo base_url('assets/certificates/ARKNOX_QMS_iso.pdf'); ?>" target="_blank" class="enterprise-card-link">
                                View Certificate <i class="fas fa-external-link-alt"></i>
                            </a>
                        </div>
                    </div>
                </div>

                <!-- Startup India Card -->
                <div class="col-lg-6 col-md-6">
                    <div class="enterprise-card">
                        <div class="enterprise-card-image">
                            <img src="<?php echo base_url('assets/images/startup-indi.jpeg'); ?>" alt="Startup India">
                        </div>
                        <div class="enterprise-card-body">
                            <h4 class="enterprise-card-title">Startup India Recognized</h4>
                            <p class="enterprise-card-text">
                                Committed to driving innovation and building cutting-edge solutions, transforming ideas into reality.
                            </p>
                            <a href="<?php echo base_url('assets/certificates/startup.pdf'); ?>" target="_blank" class="enterprise-card-link">
                                View Certificate <i class="fas fa-external-link-alt"></i>
                            </a>
                        </div>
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

        body.modal-open .sticky-bar-wrapper {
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

        /* ============================================
           STICKY BAR - MODERN REDESIGN
           ============================================ */

        /* Wrapper - Controls positioning and container */
        .sticky-bar-wrapper {
            position: fixed;
            bottom: 0;
            left: 0;
            right: 0;
            z-index: 9999;
            padding: 0;
            margin: 0;
        }

        /* Main Sticky Bar Container */
        .sticky-bar {
            background: linear-gradient(to bottom, #ffffff 0%, #fefefe 100%);
            color: #333;
            box-shadow: 0 -8px 30px rgba(242, 92, 5, 0.15), 0 -2px 10px rgba(0, 0, 0, 0.08);
            position: relative;
            transition: all 0.3s ease;
            animation: slideUp 0.5s ease-out;
            overflow: hidden;
        }

        /* Orange gradient border at top with rounded corners */
        .sticky-bar::before {
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            height: 3px;
            background: linear-gradient(to right, #F25C05, #ff8534);
            border-radius: inherit;
        }

        @keyframes slideUp {
            from {
                transform: translateY(100%);
                opacity: 0;
            }
            to {
                transform: translateY(0);
                opacity: 1;
            }
        }

        /* Close Button - Modern Design */
        .sticky-bar-close {
            position: absolute;
            top: 8px;
            right: 8px;
            background: linear-gradient(135deg, #F25C05, #ff8534);
            border: none;
            color: white;
            font-size: 16px;
            cursor: pointer;
            z-index: 10001;
            padding: 0;
            width: 28px;
            height: 28px;
            display: flex;
            align-items: center;
            justify-content: center;
            border-radius: 50%;
            transition: all 0.3s ease;
            box-shadow: 0 2px 8px rgba(242, 92, 5, 0.3);
        }

        .sticky-bar-close:hover {
            background: linear-gradient(135deg, #ff8534, #F25C05);
            transform: rotate(90deg) scale(1.1);
            box-shadow: 0 4px 12px rgba(242, 92, 5, 0.5);
        }

        .sticky-bar-close:active {
            transform: rotate(90deg) scale(0.95);
        }

        /* Content Container */
        .sticky-bar-content {
            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: 12px;
            padding: 12px 15px;
        }

        /* Image Wrapper and Container */
        .sticky-bar-image-wrapper {
            flex-shrink: 0;
        }

        .sticky-bar-image-container {
            width: 70px;
            height: 70px;
            border-radius: 50%;
            overflow: hidden;
            border: 3px solid #F25C05;
            box-shadow: 0 4px 12px rgba(242, 92, 5, 0.2);
            background: white;
            display: flex;
            align-items: center;
            justify-content: center;
            position: relative;
        }

        .sticky-bar-image-container::before {
            content: '';
            position: absolute;
            inset: -3px;
            border-radius: 50%;
            padding: 3px;
            background: linear-gradient(135deg, #F25C05, #ff8534);
            -webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
            mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
            -webkit-mask-composite: xor;
            mask-composite: exclude;
        }

        .sticky-bar-img {
            width: 100%;
            height: 100%;
            object-fit: cover;
            transition: all 0.5s ease;
        }

        /* Info Section */
        .sticky-bar-info {
            flex: 1;
            display: flex;
            flex-direction: column;
            gap: 6px;
            min-width: 0;
        }

        /* Text Content */
        .sticky-bar-text {
            display: flex;
            flex-direction: column;
            gap: 2px;
        }

        .sticky-bar-title {
            font-weight: 700;
            font-family: 'Karla', sans-serif;
            font-size: 16px;
            line-height: 1.3;
            color: #1a1a1a;
            margin: 0;
            min-height: 22px;
            display: flex;
            align-items: center;
        }

        .sticky-bar-desc {
            font-weight: 500;
            font-family: 'Karla', sans-serif;
            font-size: 13px;
            line-height: 1.2;
            color: #555;
            margin: 0;
            min-height: 16px;
            display: flex;
            align-items: center;
        }

        .limited-time-badge {
            display: inline-block;
            font-size: 11px;
            color: #F25C05;
            font-weight: 600;
            background: linear-gradient(135deg, rgba(242, 92, 5, 0.1), rgba(255, 133, 52, 0.1));
            padding: 3px 10px;
            border-radius: 12px;
            border: 1px solid rgba(242, 92, 5, 0.2);
            width: fit-content;
            margin-top: 4px;
        }

        /* Price Wrapper */
        .sticky-bar-price-wrapper {
            display: flex;
            align-items: center;
            gap: 8px;
        }

        .sticky-bar-prices {
            display: flex;
            flex-direction: column;
            align-items: flex-start;
            gap: 2px;
        }

        .offer-price {
            font-size: 24px;
            font-weight: 800;
            color: #F25C05;
            line-height: 1;
            text-shadow: 0 1px 2px rgba(242, 92, 5, 0.1);
            transition: all 0.5s ease;
        }

        .original-price {
            font-size: 14px;
            color: #999;
            line-height: 1;
            transition: all 0.5s ease;
        }

        .original-price s {
            text-decoration: line-through;
            text-decoration-thickness: 1.5px;
        }

        /* CTA Button Section */
        .sticky-bar-cta {
            flex-shrink: 0;
        }

        .button-text {
            display: flex;
            align-items: center;
            gap: 6px;
        }

        .button-icon {
            font-size: 14px;
            animation: ring 2s infinite ease-in-out;
        }

        @keyframes ring {
            0%, 100% { transform: rotate(0deg); }
            10%, 30% { transform: rotate(-15deg); }
            20%, 40% { transform: rotate(15deg); }
        }

        /* Smooth transitions for content changes */
        #offer-image, #offer-price, #original-price {
            transition: all 0.5s ease;
        }

        /* Typewriter cursor animation */
        .cursor {
            animation: blink 1s infinite;
            color: #F25C05;
            font-weight: bold;
            margin-left: 2px;
        }

        @keyframes blink {
            0%, 50% { opacity: 1; }
            51%, 100% { opacity: 0; }
        }

        /* ============================================
           RESPONSIVE BREAKPOINTS
           ============================================ */

        /* Mobile (< 576px) - Edge-to-edge, compact */
        @media (max-width: 575.98px) {
            .sticky-bar-wrapper {
                padding: 0;
                border-radius: 25px 25px 0 0;
                overflow: hidden;
            }

            .sticky-bar {
                border-radius: 25px 25px 0 0;
                border-left: none;
                border-right: none;
                margin: 0;
            }

            .sticky-bar-content {
                padding: 10px 12px;
                gap: 10px;
                flex-wrap: wrap;
            }

            .sticky-bar-info {
                order: 1;
            }

            .sticky-bar-cta {
                order: 2;
                flex: 1 1 100%;
                width: 100%;
                margin-top: 8px;
            }

            .sticky-bar-close {
                top: 6px;
                right: 6px;
                width: 26px;
                height: 26px;
                font-size: 14px;
            }

            .sticky-bar-image-container {
                width: 55px;
                height: 55px;
                border-width: 2px;
            }

            .sticky-bar-title {
                font-size: 14px;
                min-height: 18px;
            }

            .sticky-bar-desc {
                font-size: 12px;
                min-height: 14px;
            }

            .limited-time-badge {
                font-size: 10px;
                padding: 2px 8px;
            }

            .offer-price {
                font-size: 20px;
            }

            .original-price {
                font-size: 12px;
            }

            .button-text i {
                display: none;
            }

            .button-icon {
                font-size: 12px;
            }
        }

        /* Small Mobile (< 400px) - Ultra compact */
        @media (max-width: 399.98px) {
            .sticky-bar-content {
                flex-wrap: wrap;
                gap: 8px;
            }

            .sticky-bar-image-container {
                width: 50px;
                height: 50px;
            }

            .sticky-bar-info {
                flex: 1 1 calc(100% - 70px);
                order: 1;
            }

            .sticky-bar-cta {
                flex: 1 1 100%;
                width: 100%;
                order: 2;
                margin-top: 8px;
            }

            .sticky-bar-title {
                font-size: 13px;
            }

            .sticky-bar-desc {
                font-size: 11px;
            }

            .offer-price {
                font-size: 18px;
            }
        }

        /* Tablet (576px - 768px) - Slight margins */
        @media (min-width: 576px) and (max-width: 767.98px) {
            .sticky-bar-wrapper {
                padding: 0 10px 10px 10px;
            }

            .sticky-bar {
                border-radius: 12px;
                margin: 0;
            }

            .sticky-bar-content {
                padding: 12px 15px;
            }

            .sticky-bar-image-container {
                width: 65px;
                height: 65px;
            }

            .sticky-bar-title {
                font-size: 15px;
            }

            .sticky-bar-desc {
                font-size: 12px;
            }

            .offer-price {
                font-size: 22px;
            }

        }

        /* Desktop (≥ 768px) - Full design with margins and border-radius */
        @media (min-width: 768px) {
            .sticky-bar-wrapper {
                padding: 0 15px 15px 15px;
                max-width: 1400px;
                margin: 0 auto;
                left: 50%;
                transform: translateX(-50%);
            }

            .sticky-bar {
                border-radius: 15px;
                margin: 0 auto;
            }

            .sticky-bar-content {
                padding: 15px 20px;
                gap: 15px;
            }

            .sticky-bar-image-container {
                width: 80px;
                height: 80px;
            }

            .sticky-bar-title {
                font-size: 17px;
            }

            .sticky-bar-desc {
                font-size: 14px;
            }

            .offer-price {
                font-size: 26px;
            }

            .original-price {
                font-size: 13px;
            }

        }

        /* Large Desktop (≥ 1200px) - Maximum width container */
        @media (min-width: 1200px) {
            .sticky-bar-wrapper {
                padding: 0 20px 20px 20px;
                max-width: 1200px;
            }

            .sticky-bar-content {
                padding: 16px 25px;
                gap: 18px;
            }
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

        /* ========================================
           SECTION 1: PROJECTS SECTION STYLES
        ======================================== */

        /* Section Title Styling */
        .section-title {
            color: var(--primary-color);
            font-weight: bold;
            font-family: 'Karla', sans-serif;
            font-size: 2.5rem;
            line-height: 1.3;
            margin-bottom: 1rem;
            position: relative;
            display: inline-block;
        }

        .section-title::after {
            content: '';
            position: absolute;
            bottom: -10px;
            left: 50%;
            transform: translateX(-50%);
            width: 80px;
            height: 4px;
            background: linear-gradient(90deg, #F25C05 0%, #ff8534 100%);
            border-radius: 2px;
        }

        .section-subtitle {
            color: #666;
            font-size: 1.1rem;
            line-height: 1.6;
            max-width: 700px;
            margin: 0 auto 3rem;
        }

        /* Project Tabs Styling */
        .project-tabs {
            display: flex;
            justify-content: center;
            gap: 1rem;
            margin-bottom: 3rem;
            flex-wrap: wrap;
        }

        /* Project Cards Styling */
        .custom-card {
            background: white;
            border-radius: 15px;
            overflow: hidden;
            box-shadow: 0 5px 20px rgba(0, 0, 0, 0.08);
            transition: all 0.3s ease;
            margin-bottom: 30px;
            height: 100%;
            display: flex;
            flex-direction: column;
        }

        .custom-card:hover {
            transform: translateY(-10px);
            box-shadow: 0 15px 40px rgba(0, 0, 0, 0.15);
        }

        .custom-card .card-img-top {
            height: 250px;
            object-fit: cover;
            position: relative;
        }

        .custom-card .project-image-wrapper {
            position: relative;
            overflow: hidden;
        }

        .custom-card .project-overlay {
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: linear-gradient(180deg, transparent 0%, rgba(242, 92, 5, 0.8) 100%);
            opacity: 0;
            transition: opacity 0.3s ease;
            display: flex;
            align-items: flex-end;
            justify-content: center;
            padding: 20px;
        }

        .custom-card:hover .project-overlay {
            opacity: 1;
        }

        .custom-card .view-project-btn {
            background: white;
            color: #F25C05;
            padding: 10px 25px;
            border-radius: 50px;
            font-weight: 600;
            text-decoration: none;
            transform: translateY(20px);
            transition: transform 0.3s ease;
            display: inline-block;
        }

        .custom-card:hover .view-project-btn {
            transform: translateY(0);
        }

        .custom-card .card-body {
            padding: 20px;
            flex-grow: 1;
        }

        .custom-card .card-title {
            color: #333;
            font-weight: 700;
            font-size: 1.3rem;
            margin-bottom: 10px;
        }

        .custom-card .card-text {
            color: #666;
            line-height: 1.6;
            font-size: 0.95rem;
        }

        /* ========================================
           SECTION 2: VIDEO TESTIMONIALS STYLES
        ======================================== */

        .testimonial-section {
            background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
            padding: 80px 0;
        }

        .video-slider-section {
            background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
            padding: 80px 0;
        }

        /* Video Card Styling */
        .video-card {
            background: white;
            border-radius: 15px;
            overflow: hidden;
            box-shadow: 0 5px 20px rgba(0, 0, 0, 0.08);
            transition: all 0.3s ease;
            margin: 15px;
            cursor: pointer;
        }

        .video-card:hover {
            transform: translateY(-10px);
            box-shadow: 0 15px 40px rgba(0, 0, 0, 0.15);
        }

        .video-thumbnail-wrapper {
            position: relative;
            overflow: hidden;
            height: 250px;
        }

        .video-thumbnail {
            width: 100%;
            height: 100%;
            object-fit: cover;
        }

        .video-overlay {
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: linear-gradient(180deg, transparent 0%, rgba(0, 0, 0, 0.6) 100%);
            display: flex;
            align-items: center;
            justify-content: center;
        }

        .play-button {
            width: 70px;
            height: 70px;
            border-radius: 50%;
            background: linear-gradient(135deg, #F25C05 0%, #ff8534 100%);
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 1.8rem;
            transition: all 0.3s ease;
            box-shadow: 0 5px 20px rgba(242, 92, 5, 0.4);
        }

        .video-card:hover .play-button {
            transform: scale(1.15);
            box-shadow: 0 8px 30px rgba(242, 92, 5, 0.6);
        }

        .play-button i {
            margin-left: 3px;
        }

        .client-info {
            padding: 20px;
            text-align: center;
        }

        .client-name {
            font-size: 1.1rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 5px;
        }

        .client-role {
            font-size: 0.9rem;
            color: #666;
        }

        /* See All Reviews Button */
        /* ========================================
           SECTION 3: FAQ SECTION STYLES
        ======================================== */

        .faq-section {
            background: linear-gradient(135deg, #ffffff 0%, #f8f9fa 100%);
            padding: 80px 0;
        }

        .faq_section {
            background: linear-gradient(135deg, #ffffff 0%, #f8f9fa 100%);
            padding: 80px 0;
        }

        .faq-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 25px;
        }

        .faq-card {
            background: white;
            border-radius: 15px;
            box-shadow: 0 5px 20px rgba(0, 0, 0, 0.08);
            border-left: 5px solid #F25C05;
            transition: all 0.3s ease;
            overflow: hidden;
            margin-bottom: 20px;
        }

        .faq-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 10px 30px rgba(0, 0, 0, 0.12);
        }

        .faq-card .card {
            border: none;
            background: transparent;
            margin-bottom: 0;
        }

        .faq-card .card-header {
            background: white;
            border: none;
            padding: 0;
        }

        .faq-question {
            width: 100%;
            text-align: left;
            background: none;
            border: none;
            padding: 20px 25px;
            font-size: 1.1rem;
            font-weight: 700;
            color: #333;
            display: flex;
            justify-content: space-between;
            align-items: center;
            cursor: pointer;
            transition: all 0.3s ease;
            text-decoration: none;
        }

        .faq-question:hover {
            background: #f8f9fa;
            color: #F25C05;
        }

        .faq-question:focus {
            outline: none;
            box-shadow: none;
        }

        .faq-question[aria-expanded="true"] {
            background: #f8f9fa;
            color: #F25C05;
        }

        .faq-icon {
            color: #F25C05;
            font-size: 1.2rem;
            transition: transform 0.3s ease;
        }

        .faq-question[aria-expanded="true"] .icon_faq.fa-plus::before {
            content: "\f068";
        }

        .faq-question[aria-expanded="false"] .icon_faq.fa-plus::before {
            content: "\f067";
        }

        .faq-answer {
            padding: 0 25px 20px 25px;
            background: #f8f9fa;
        }

        .faq-answer p {
            color: #666;
            line-height: 1.8;
            font-size: 1rem;
            margin: 0;
        }

        .faq_panel .card-body {
            background: #f8f9fa;
            padding: 0 25px 20px 25px;
        }

        .faq_panel .card-body p {
            color: #666;
            line-height: 1.8;
            font-size: 1rem;
            margin: 0;
        }

        /* Two Column Layout for FAQs */
        @media (min-width: 992px) {
            .faq-two-column {
                display: grid;
                grid-template-columns: repeat(2, 1fr);
                gap: 25px;
            }

            .faq-two-column .faq-card {
                margin-bottom: 0;
            }

            /* First FAQ spans full width */
            .faq-two-column .faq-card:first-child {
                grid-column: 1 / -1;
            }
        }

        /* Responsive Styles */
        @media (max-width: 991px) {
            .faq-grid {
                grid-template-columns: 1fr;
            }

            .section-title {
                font-size: 2rem;
            }

            .section-subtitle {
                font-size: 1rem;
            }
        }

        @media (max-width: 768px) {
            .section-title {
                font-size: 1.8rem;
            }

            .custom-card .card-img-top {
                height: 200px;
            }

            .video-thumbnail-wrapper {
                height: 200px;
            }

            .play-button {
                width: 60px;
                height: 60px;
                font-size: 1.5rem;
            }

            .faq-question {
                font-size: 1rem;
                padding: 15px 20px;
            }

            .faq-answer {
                padding: 0 20px 15px 20px;
            }

            .faq_panel .card-body {
                padding: 0 20px 15px 20px;
            }
        }

        /* Loading Spinner Styling */
        #projects-loading,
        #video-testimonials-loading {
            min-height: 300px;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
        }

        .spinner-border {
            width: 3rem;
            height: 3rem;
            border-width: 0.3rem;
        }

        .text-primary {
            color: #F25C05 !important;
        }

        /* Floating WhatsApp Button */
        .whatsapp-float {
            position: fixed;
            bottom: 100px;
            right: 25px;
            width: 60px;
            height: 60px;
            background: linear-gradient(135deg, #25D366 0%, #128C7E 100%);
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 32px;
            box-shadow: 0 8px 25px rgba(37, 211, 102, 0.5);
            z-index: 9998;
            transition: all 0.3s ease;
            text-decoration: none;
            animation: whatsapp-pulse 2s ease-in-out infinite;
        }

        .whatsapp-float:hover {
            transform: scale(1.1) translateY(-5px);
            box-shadow: 0 12px 35px rgba(37, 211, 102, 0.7);
            color: white;
            text-decoration: none;
        }

        .whatsapp-float i {
            animation: whatsapp-shake 1s ease-in-out infinite;
        }

        @keyframes whatsapp-pulse {
            0%, 100% {
                box-shadow: 0 8px 25px rgba(37, 211, 102, 0.5),
                            0 0 0 0 rgba(37, 211, 102, 0.7);
            }
            50% {
                box-shadow: 0 8px 25px rgba(37, 211, 102, 0.5),
                            0 0 0 15px rgba(37, 211, 102, 0);
            }
        }

        @keyframes whatsapp-shake {
            0%, 100% {
                transform: rotate(0deg);
            }
            10%, 30%, 50%, 70%, 90% {
                transform: rotate(-10deg);
            }
            20%, 40%, 60%, 80% {
                transform: rotate(10deg);
            }
        }

        /* Responsive adjustments for WhatsApp button */
        @media (max-width: 768px) {
            .whatsapp-float {
                bottom: 80px;
                right: 15px;
                width: 55px;
                height: 55px;
                font-size: 28px;
            }
        }

        @media (max-width: 480px) {
            .whatsapp-float {
                bottom: 70px;
                right: 12px;
                width: 50px;
                height: 50px;
                font-size: 26px;
            }
        }

        /* Go to Top Button - Below WhatsApp */
        .go-top-float {
            position: fixed;
            bottom: 30px;
            right: 25px;
            width: 60px;
            height: 60px;
            background: linear-gradient(135deg, #F25C05, #ff7a3d);
            color: white;
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            box-shadow: 0 8px 25px rgba(242, 92, 5, 0.5);
            z-index: 9998;
            transition: all 0.3s ease;
            animation: go-top-pulse 2s ease-in-out infinite;
        }

        .go-top-float:hover {
            transform: scale(1.1) translateY(-5px);
            box-shadow: 0 12px 35px rgba(242, 92, 5, 0.7);
        }

        .go-top-float i {
            font-size: 24px;
            color: white;
        }

        @keyframes go-top-pulse {
            0%, 100% {
                box-shadow: 0 8px 25px rgba(242, 92, 5, 0.5),
                            0 0 0 0 rgba(242, 92, 5, 0.7);
            }
            50% {
                box-shadow: 0 8px 25px rgba(242, 92, 5, 0.5),
                            0 0 0 15px rgba(242, 92, 5, 0);
            }
        }

        /* Responsive adjustments for Go to Top button */
        @media (max-width: 768px) {
            .go-top-float {
                bottom: 20px;
                right: 15px;
                width: 55px;
                height: 55px;
            }

            .go-top-float i {
                font-size: 22px;
            }
        }

        @media (max-width: 480px) {
            .go-top-float {
                bottom: 15px;
                right: 12px;
                width: 50px;
                height: 50px;
            }

            .go-top-float i {
                font-size: 20px;
            }
        }

        /* Tab Navigation Spacing */
        #pills-tab {
            gap: 15px;
        }

        #pills-tab .nav-item {
            margin: 0;
        }

        /* Responsive gap for mobile */
        @media (max-width: 576px) {
            #pills-tab {
                gap: 10px;
            }
        }
    </style>

    <!-- tab layout -->
    <section class="container py-5" id="projects-section">
        <!-- Section Header -->
        <div class="text-center mb-5">
            <h2 class="section-title">Over 1000+ Successful Projects Delivered</h2>
            <p class="section-subtitle">Explore our portfolio of successful web and mobile applications delivered to clients worldwide</p>
        </div>

        <!-- Tabs Buttons -->
        <ul class="nav nav-pills justify-content-center mb-5" id="pills-tab" role="tablist">
            <li class="nav-item" role="presentation">
                <button class="button active" id="pills-web-tab" data-bs-toggle="pill" data-bs-target="#pills-web"
                    type="button" role="tab" aria-controls="pills-web" aria-selected="true">
                    <i class="fas fa-globe"></i> Web
                </button>
            </li>
            <li class="nav-item" role="presentation">
                <button class="button-outline" id="pills-app-tab" data-bs-toggle="pill" data-bs-target="#pills-app"
                    type="button" role="tab" aria-controls="pills-app" aria-selected="false">
                    <i class="fab fa-android"></i> Application
                </button>
            </li>
        </ul>

        <!-- Tab Content -->
        <div class="tab-content" id="pills-tabContent">
            <!-- Loading Placeholder -->
            <div id="projects-loading" class="text-center py-5">
                <div class="spinner-border text-primary" role="status">
                    <span class="visually-hidden">Loading...</span>
                </div>
                <p class="mt-3 text-muted">Loading projects...</p>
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
            <!-- Section Header -->
            <div class="text-center mb-5">
                <h2 class="section-title">Over 1000+ People Trust Us</h2>
                <p class="section-subtitle">Don't just take our word for it - hear from our satisfied clients who've experienced the Arknox difference</p>
            </div>

            <!-- Loading Placeholder for Video Testimonials -->
            <div id="video-testimonials-loading" class="text-center py-5" style="display: none;">
                <div class="spinner-border text-primary" role="status">
                    <span class="visually-hidden">Loading...</span>
                </div>
                <p class="mt-3 text-muted">Loading video testimonials...</p>
            </div>

            <!-- Owl Carousel Container -->
            <div id="video-testimonials-container">
                <!-- Video testimonials will be loaded here via lazy loading -->
            </div>

            <!-- See All Reviews Button -->
            <div class="text-center mt-5">
                <a href="<?php echo base_url('testimonials') ?>" class="button">
                    See All Reviews by Our Customers
                </a>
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
            <!-- Section Header -->
            <div class="text-center mb-5" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="300">
                <h2 class="section-title">FAQ - Frequently Asked Questions</h2>
                <p class="section-subtitle">Got questions? We've got answers! Find quick solutions to common queries about our services</p>
            </div>

            <div class="faq_panel">
                <div class="accordion faq-two-column" id="accordionExample">

                    <!-- Loop through FAQs dynamically -->
                    <?php if (!empty($faqs)): ?>
                        <?php foreach ($faqs as $index => $faq): ?>
                            <div class="faq-card" data-aos="fade-up" data-aos-duration="1500">
                                <div class="card">
                                    <div class="card-header" id="heading<?php echo $index; ?>">
                                        <h2 class="mb-0">
                                            <button class="btn btn-link faq-question d-flex justify-content-between align-items-center w-100"
                                                type="button" data-bs-toggle="collapse"
                                                data-bs-target="#collapse<?php echo $index; ?>"
                                                aria-expanded="<?php echo $index === 0 ? 'true' : 'false'; ?>"
                                                aria-controls="collapse<?php echo $index; ?>">
                                                <span><?php echo $faq->question; ?></span>
                                                <i class="icon_faq fas fa-plus faq-icon"></i>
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
                            </div>
                        <?php endforeach; ?>
                    <?php else: ?>
                        <p class="text-center">No FAQs available at the moment.</p>
                    <?php endif; ?>

                </div>
            </div>
        </div>
    </section>
    <!-- FAQ-Section end -->


    <!-- Load navigation menu -->
    <?php $this->load->view('footer'); ?>

    <!-- sticky bar -->
    <div class="sticky-bar-wrapper">
        <div class="sticky-bar">
            <!-- Close button -->
            <button class="sticky-bar-close" onclick="hideStickyBar()" aria-label="Close offer bar">
                <i class="fas fa-times"></i>
            </button>

            <div class="sticky-bar-content">
                <!-- Product Image -->
                <div class="sticky-bar-image-wrapper">
                    <div class="sticky-bar-image-container">
                        <img id="offer-image" src="<?php echo base_url('assets/images/contact-mi.jpeg'); ?>" alt="Offer Image" class="sticky-bar-img">
                    </div>
                </div>

                <!-- Content Section -->
                <div class="sticky-bar-info">
                    <div class="sticky-bar-text">
                        <h2 id="offer-title" class="sticky-bar-title">
                            <span id="typewriter-title"></span><span class="cursor">|</span>
                        </h2>
                        <p id="offer-description" class="sticky-bar-desc">
                            <span id="typewriter-desc"></span>
                        </p>
                        <span class="limited-time-badge">Limited Time Offer</span>
                    </div>

                    <!-- Price Section -->
                    <div class="sticky-bar-price-wrapper">
                        <div class="sticky-bar-prices">
                            <div id="offer-price" class="offer-price">Rs 4,999/-</div>
                            <div id="original-price" class="original-price"><s>Rs 10,998</s></div>
                        </div>
                    </div>
                </div>

                <!-- CTA Button -->
                <div class="sticky-bar-cta">
                    <a href="tel:+918787388949" class="button">
                        <span id="button-text" class="button-text">
                            <i class="fas fa-graduation-cap"></i> ₹4,999 /- Get School Software
                        </span>
                        <i class="fa fa-phone button-icon"></i>
                    </a>
                </div>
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

    <!-- <script>
        // Disable right-click context menu on iframes
        document.addEventListener('contextmenu', function (e) {
            e.preventDefault();
        }, false);
    </script> -->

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
            $('.sticky-bar-wrapper').fadeOut(300);
            // Don't store in localStorage so it shows again on refresh
        }

        $(document).ready(function () {
            // Hero Background Slideshow
            let currentSlide = 0;
            const slides = $('.hero-bg-slide');
            const totalSlides = slides.length;

            if (totalSlides > 1) {
                function nextSlide() {
                    slides.eq(currentSlide).removeClass('active');
                    currentSlide = (currentSlide + 1) % totalSlides;
                    slides.eq(currentSlide).addClass('active');
                }

                // Change slide every 5 seconds
                setInterval(nextSlide, 5000);
            }

            // Always show sticky bar on page load (don't check localStorage)
            $('.sticky-bar-wrapper').show();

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

    <!-- Floating WhatsApp Button -->
    <a href="https://wa.me/918787388949" target="_blank" class="whatsapp-float" aria-label="Chat on WhatsApp">
        <i class="fab fa-whatsapp"></i>
    </a>

    <!-- Go to Top Button -->
    <div class="go-top-float" style="display: none;">
        <i class="fas fa-arrow-up"></i>
    </div>

    <!-- CountUp.js Library -->
    <script src="https://cdn.jsdelivr.net/npm/countup@1.8.2/dist/countUp.min.js"></script>

    <!-- Kursor.js Library -->
    <script src="https://unpkg.com/kursor"></script>

    <!-- CountUp Animation Script -->
    <script>
        // Initialize CountUp on scroll
        document.addEventListener('DOMContentLoaded', function() {
            let countupInitialized = false;

            function initializeCounters() {
                if (countupInitialized) return;

                const counters = document.querySelectorAll('.count');
                counters.forEach(counter => {
                    const target = parseInt(counter.getAttribute('data-count'));

                    // CountUp v1.x syntax
                    const options = {
                        useEasing: true,
                        useGrouping: true,
                        separator: ',',
                        decimal: '.'
                    };

                    const countUp = new CountUp(counter, 0, target, 0, 2.5, options);

                    if (!countUp.error) {
                        countUp.start();
                    } else {
                        console.error(countUp.error);
                    }
                });

                countupInitialized = true;
            }

            // Check if stats section is in viewport
            function isStatsInView() {
                const statsSection = document.getElementById('stats');
                if (!statsSection) return false;

                const rect = statsSection.getBoundingClientRect();
                return (
                    rect.top <= (window.innerHeight || document.documentElement.clientHeight) &&
                    rect.bottom >= 0
                );
            }

            // Trigger animation on scroll
            window.addEventListener('scroll', function() {
                if (isStatsInView() && !countupInitialized) {
                    initializeCounters();
                }
            });

            // Check on page load
            if (isStatsInView()) {
                initializeCounters();
            }
        });
    </script>

    <!-- Hero Image Slideshow Script -->
    <script>
        document.addEventListener('DOMContentLoaded', function() {
            // ===== HERO IMAGE SLIDESHOW WITH ENHANCED TRANSITIONS =====
            // Handle mobile and desktop slideshows separately
            function initializeSlideshow(container) {
                const heroImages = container.querySelectorAll('.hero-person-image');
                if (heroImages.length > 1) {
                    let currentIndex = 0;
                    const rotationInterval = 5000; // Change image every 5 seconds

                    function changeHeroImage() {
                        // Remove active class from current image
                        heroImages[currentIndex].classList.remove('active');

                        // Move to next image
                        currentIndex = (currentIndex + 1) % heroImages.length;

                        // Add active class to new image
                        heroImages[currentIndex].classList.add('active');
                    }

                    // Change image at specified interval
                    setInterval(changeHeroImage, rotationInterval);
                }
            }

            // Initialize both mobile and desktop slideshows
            const mobileSlideshow = document.querySelector('.hero-image-mobile');
            const desktopSlideshow = document.querySelector('.hero-image-desktop');

            if (mobileSlideshow) {
                initializeSlideshow(mobileSlideshow);
            }
            if (desktopSlideshow) {
                initializeSlideshow(desktopSlideshow);
            }

            // ===== GO TO TOP BUTTON FUNCTIONALITY =====
            const goTopButton = document.querySelector('.go-top-float');

            // Show/hide button on scroll
            window.addEventListener('scroll', function() {
                if (window.pageYOffset > 100) {
                    goTopButton.style.display = 'flex';
                } else {
                    goTopButton.style.display = 'none';
                }
            });

            // Scroll to top on click
            goTopButton.addEventListener('click', function() {
                window.scrollTo({
                    top: 0,
                    behavior: 'smooth'
                });
            });
        });
    </script>

    <!-- Kursor.js Initialization -->
    <script>
        new kursor({
            type: 1,
            color: '#F25C05',
            removeDefaultCursor: false
        });
    </script>

</body>

</html>
