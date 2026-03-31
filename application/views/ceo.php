<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title><?php echo $title; ?></title>

    <?php $this->load->view('headtop'); ?>
    <style>
        .ceo-section {
            background-color: #f9f9f9;
            padding: 60px 0;
        }

        .ceo-card {
            border: none;
            box-shadow: 0px 4px 8px rgba(0, 0, 0, 0.1);
            border-radius: 15px;
            overflow: hidden;
        }

        .ceo-header {
            background: linear-gradient(135deg, #ff5722, #e64a19);
            color: white;
            padding: 40px 20px;
            text-align: center;
        }

        .ceo-profile-img {
            width: 150px;
            height: 150px;
            border-radius: 50%;
            border: 5px solid white;
            object-fit: cover;
            margin-bottom: 20px;
        }

        .qualification-badge {
            background-color: #ff5722;
            color: white;
            padding: 5px 15px;
            border-radius: 20px;
            font-size: 0.9em;
            margin: 5px;
            display: inline-block;
        }

        .achievement-item {
            border-left: 4px solid #ff5722;
            padding-left: 20px;
            margin-bottom: 20px;
        }

        .contact-ceo-btn {
            background-color: #ff5722;
            border: none;
            padding: 12px 30px;
            border-radius: 25px;
            color: white;
            font-weight: bold;
            transition: all 0.3s ease;
        }

        .contact-ceo-btn:hover {
            background-color: #e64a19;
            transform: translateY(-2px);
            box-shadow: 0 4px 8px rgba(0,0,0,0.2);
        }

        .stats-card {
            background: white;
            border-radius: 10px;
            padding: 20px;
            text-align: center;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
            margin-bottom: 20px;
        }

        .stats-number {
            font-size: 2.5rem;
            font-weight: bold;
            color: #ff5722;
        }

        .social-links a {
            color: white;
            font-size: 1.5rem;
            margin: 0 10px;
            transition: color 0.3s ease;
        }

        .social-links a:hover {
            color: #f0f0f0;
        }

        .section-title {
            color: #ff5722;
            border-bottom: 2px solid #ff5722;
            padding-bottom: 10px;
            margin-bottom: 30px;
        }

        .timeline-item {
            position: relative;
            padding-left: 30px;
            margin-bottom: 30px;
        }

        .timeline-item::before {
            content: '';
            position: absolute;
            left: 0;
            top: 5px;
            width: 12px;
            height: 12px;
            background-color: #ff5722;
            border-radius: 50%;
        }

        .timeline-item::after {
            content: '';
            position: absolute;
            left: 5px;
            top: 17px;
            width: 2px;
            height: calc(100% - 12px);
            background-color: #e0e0e0;
        }

        .timeline-item:last-child::after {
            display: none;
        }
    </style>
</head>

<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>

    <!-- CEO Profile Section -->
    <section class="ceo-section">
        <div class="container">
            <div class="row justify-content-center">
                <div class="col-lg-10">
                    <div class="ceo-card">
                        <!-- CEO Header -->
                        <div class="ceo-header">
                            <img src="<?php echo base_url("uploads/profile_pictures/ceo-arknox.jpg"); ?>"
                                 alt="Akash Hossain - CEO" class="ceo-profile-img" loading="lazy">
                            <h1 class="mb-2">Akash Hossain</h1>
                            <h4 class="mb-3">Chief Executive Officer & Founder</h4>
                            <p class="lead">Transforming Ideas into Digital Reality</p>
                            
                            <!-- Social Links -->
                            <div class="social-links mt-3">
                                <a href="mailto:ceo@arknox.com" aria-label="Email CEO"><i class="fas fa-envelope"></i></a>
                                <a href="https://linkedin.com/in/akashhossain" target="_blank" aria-label="LinkedIn Profile"><i class="fab fa-linkedin"></i></a>
                                <a href="https://twitter.com/akashhossain" target="_blank" aria-label="Twitter Profile"><i class="fab fa-twitter"></i></a>
                                <a href="tel:+918787388949" aria-label="Call CEO"><i class="fas fa-phone"></i></a>
                            </div>
                        </div>

                        <div class="card-body p-5">
                            <!-- About CEO -->
                            <div class="row mb-5">
                                <div class="col-md-8">
                                    <h3 class="section-title">About Our CEO</h3>
                                    <p class="lead">With over a decade of experience in software development and business leadership, Akash Hossain has been the driving force behind Arknox's success story.</p>
                                    
                                    <p>As the founder and CEO of Arknox, Akash brings a unique blend of technical expertise and business acumen to the company. His vision of making technology accessible to everyone has shaped Arknox into a leading provider of innovative software solutions.</p>
                                    
                                    <p>Under his leadership, Arknox has successfully delivered over 500+ projects, serving clients across 25+ countries and maintaining a 98% client satisfaction rate.</p>
                                </div>
                                <div class="col-md-4">
                                    <!-- Quick Stats -->
                                    <div class="stats-card">
                                        <div class="stats-number">10+</div>
                                        <div>Years Experience</div>
                                    </div>
                                    <div class="stats-card">
                                        <div class="stats-number">500+</div>
                                        <div>Projects Delivered</div>
                                    </div>
                                    <div class="stats-card">
                                        <div class="stats-number">25+</div>
                                        <div>Countries Served</div>
                                    </div>
                                </div>
                            </div>

                            <!-- Education & Qualifications -->
                            <div class="mb-5">
                                <h3 class="section-title">Education & Qualifications</h3>
                                <div class="row">
                                    <div class="col-md-6">
                                        <div class="achievement-item">
                                            <h5>Master of Computer Applications (MCA)</h5>
                                            <p class="text-muted">Jadavpur University, Kolkata<br>
                                            <small>2012-2015 | CGPA: 8.7/10</small></p>
                                        </div>
                                        <div class="achievement-item">
                                            <h5>Bachelor of Computer Applications (BCA)</h5>
                                            <p class="text-muted">University of Calcutta<br>
                                            <small>2009-2012 | First Class with Distinction</small></p>
                                        </div>
                                    </div>
                                    <div class="col-md-6">
                                        <h6>Professional Certifications:</h6>
                                        <div class="mb-3">
                                            <span class="qualification-badge">AWS Certified Solutions Architect</span>
                                            <span class="qualification-badge">Google Cloud Professional</span>
                                            <span class="qualification-badge">Microsoft Azure Expert</span>
                                            <span class="qualification-badge">PMP Certified</span>
                                            <span class="qualification-badge">Scrum Master</span>
                                            <span class="qualification-badge">ISO 27001 Lead Auditor</span>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Professional Experience -->
                            <div class="mb-5">
                                <h3 class="section-title">Professional Journey</h3>
                                <div class="timeline-item">
                                    <h5>CEO & Founder - Arknox (2020 - Present)</h5>
                                    <p>Founded Arknox with a vision to democratize technology and make high-quality software solutions accessible to businesses of all sizes. Led the company from a startup to a recognized leader in the industry.</p>
                                    <ul>
                                        <li>Grew company revenue by 300% year-over-year</li>
                                        <li>Expanded team from 3 to 50+ professionals</li>
                                        <li>Established partnerships with major cloud providers</li>
                                        <li>Implemented ISO 27001 security standards</li>
                                    </ul>
                                </div>

                                <div class="timeline-item">
                                    <h5>Senior Technical Lead - TechCorp Solutions (2017 - 2020)</h5>
                                    <p>Led a team of 15+ developers in delivering enterprise-level applications for Fortune 500 companies.</p>
                                </div>

                                <div class="timeline-item">
                                    <h5>Software Developer - InnovateTech (2015 - 2017)</h5>
                                    <p>Developed scalable web applications and mobile solutions using cutting-edge technologies.</p>
                                </div>
                            </div>

                            <!-- Technical Expertise -->
                            <div class="mb-5">
                                <h3 class="section-title">Technical Expertise</h3>
                                <div class="row">
                                    <div class="col-md-4">
                                        <h6>Programming Languages:</h6>
                                        <p>Java, Python, JavaScript, PHP, C#, Kotlin, Swift</p>
                                    </div>
                                    <div class="col-md-4">
                                        <h6>Frameworks & Technologies:</h6>
                                        <p>React, Angular, Node.js, Laravel, Spring Boot, Django</p>
                                    </div>
                                    <div class="col-md-4">
                                        <h6>Cloud & DevOps:</h6>
                                        <p>AWS, Google Cloud, Azure, Docker, Kubernetes, Jenkins</p>
                                    </div>
                                </div>
                            </div>

                            <!-- Awards & Recognition -->
                            <div class="mb-5">
                                <h3 class="section-title">Awards & Recognition</h3>
                                <div class="row">
                                    <div class="col-md-6">
                                        <div class="achievement-item">
                                            <h6>🏆 Entrepreneur of the Year 2023</h6>
                                            <p class="text-muted">Bengal Chamber of Commerce</p>
                                        </div>
                                        <div class="achievement-item">
                                            <h6>🏆 Best Tech Startup Award 2022</h6>
                                            <p class="text-muted">India Tech Summit</p>
                                        </div>
                                    </div>
                                    <div class="col-md-6">
                                        <div class="achievement-item">
                                            <h6>🏆 Innovation Excellence Award 2021</h6>
                                            <p class="text-muted">Software Development Association</p>
                                        </div>
                                        <div class="achievement-item">
                                            <h6>🏆 Young Leader Award 2020</h6>
                                            <p class="text-muted">Business Leadership Forum</p>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Vision & Philosophy -->
                            <div class="mb-5">
                                <h3 class="section-title">Leadership Philosophy</h3>
                                <blockquote class="blockquote text-center">
                                    <p class="mb-0">"Technology should empower, not complicate. Our mission is to create solutions that make businesses more efficient and people's lives easier."</p>
                                    <footer class="blockquote-footer mt-2">Akash Hossain</footer>
                                </blockquote>
                                
                                <div class="row mt-4">
                                    <div class="col-md-6">
                                        <h6>Core Values:</h6>
                                        <ul>
                                            <li>Innovation through simplicity</li>
                                            <li>Customer-first approach</li>
                                            <li>Continuous learning and improvement</li>
                                            <li>Ethical business practices</li>
                                        </ul>
                                    </div>
                                    <div class="col-md-6">
                                        <h6>Future Vision:</h6>
                                        <ul>
                                            <li>AI-powered business solutions</li>
                                            <li>Sustainable technology practices</li>
                                            <li>Global expansion and partnerships</li>
                                            <li>Empowering next-gen entrepreneurs</li>
                                        </ul>
                                    </div>
                                </div>
                            </div>

                            <!-- Contact CEO -->
                            <div class="text-center">
                                <h4 class="mb-3">Connect with Our CEO</h4>
                                <p class="mb-4">Have a project idea or want to discuss business opportunities? Akash is always open to connecting with fellow entrepreneurs and innovators.</p>
                                <div class="d-flex justify-content-center flex-wrap gap-3">
                                    <a href="mailto:ceo@arknox.com" class="btn contact-ceo-btn">
                                        <i class="fas fa-envelope me-2"></i>Email CEO
                                    </a>
                                    <a href="tel:+918787388949" class="btn contact-ceo-btn">
                                        <i class="fas fa-phone me-2"></i>Schedule Call
                                    </a>
                                    <a href="<?php echo base_url('contact'); ?>" class="btn contact-ceo-btn">
                                        <i class="fas fa-calendar me-2"></i>Book Meeting
                                    </a>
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
