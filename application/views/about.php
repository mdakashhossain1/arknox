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


<!-- Bootstrap About Us Section -->
<section class="container my-5">
  <div class="row justify-content-center">
    <div class="col-lg-8 col-md-10">
      <div class="card shadow-sm">
        <div class="card-body">
          <h2 class="text-center mb-4">About Us</h2>
          
          <!-- Company Overview -->
          <h4 class="mb-3">Who We Are</h4>
          <p>We are a dynamic and dedicated team of innovators, driven by a shared passion for technology and a commitment to excellence. With years of experience in software development and design, we aim to bridge the gap between technology and user experience by delivering intuitive, functional, and cutting-edge solutions for a wide range of needs.</p>

          <!-- Our Mission -->
          <h4 class="mb-3">Our Mission</h4>
          <p>Our mission is simple: to enhance lives through technology. We believe that innovation and creativity should be at the heart of every project we undertake. We strive to develop products that provide meaningful impact, whether it’s by simplifying complex tasks, improving communication, or delivering entertainment. Our ultimate goal is to deliver reliable and effective solutions that solve everyday challenges for individuals and businesses alike.</p>

          <!-- Our Vision -->
          <h4 class="mb-3">Our Vision</h4>
          <p>Our vision is to be a global leader in technology solutions. We envision a future where our software and services touch millions of lives across the world, helping people stay connected, informed, and empowered. By continuing to push the boundaries of what's possible, we aim to shape the future of technology and make the digital world accessible to everyone.</p>

          <!-- Our Values -->
          <h4 class="mb-3">Our Core Values</h4>
          <ul>
            <li><strong>Innovation:</strong> Constantly seeking new ideas to create powerful, user-friendly solutions.</li>
            <li><strong>Integrity:</strong> Building trust with our clients by upholding the highest ethical standards.</li>
            <li><strong>Customer Focus:</strong> Putting the needs and satisfaction of our users at the forefront of our design and development processes.</li>
            <li><strong>Collaboration:</strong> Working closely together as a team and with our partners to deliver the best possible results.</li>
            <li><strong>Excellence:</strong> Aiming for perfection in everything we do, from initial concept to final product.</li>
          </ul>

          <!-- Our Journey -->
          <h4 class="mb-3">Our Journey</h4>
          <p>Established in 2024 Sep, we started with a small but determined team, motivated by a shared dream of transforming the way people interact with technology. Since our inception, we have continuously evolved, expanding our team and expertise to cover a wide array of industries and technologies. From humble beginnings, we have grown into a recognized leader in software development, with a portfolio that includes successful applications in sectors like education, healthcare, entertainment, and business solutions.</p>

          <!-- Our Expertise -->
          <h4 class="mb-3">Our Expertise</h4>
          <p>We specialize in developing a diverse range of software products, including mobile apps, web applications, and custom software solutions. Our expertise covers multiple platforms (iOS, Android, Web), and we are adept in a variety of programming languages and frameworks such as Java, Kotlin, Swift, Python, and more. We also stay ahead of the curve by adopting emerging technologies like Artificial Intelligence, Blockchain, and Augmented Reality to deliver cutting-edge solutions to our clients.</p>

          <!-- Why Choose Us -->
          <h4 class="mb-3">Why Choose Us</h4>
          <p>Choosing us means opting for innovation, reliability, and professionalism. We stand out from the competition because of our customer-centric approach. From the initial consultation to post-launch support, we work closely with our clients to ensure their vision is realized in a way that exceeds expectations. Our dedication to quality ensures that our solutions are not only functional but also scalable and secure.</p>

          <!-- Commitment to Sustainability -->
          <h4 class="mb-3">Our Commitment to Sustainability</h4>
          <p>We are deeply committed to sustainability and believe that technology can play a key role in creating a greener, more sustainable future. We aim to minimize our environmental footprint through energy-efficient practices and by encouraging digital transformation that helps reduce waste and promote sustainability across various industries. Our commitment to responsible innovation drives us to design solutions that not only improve lives but also contribute to a better planet.</p>

          <!-- Teamwork & Diversity -->
          <h4 class="mb-3">Teamwork and Diversity</h4>
          <p>We believe that diversity is one of our greatest strengths. Our team consists of professionals from a wide range of backgrounds and experiences, all contributing to the richness of our workplace culture. We foster an environment of inclusivity, where different ideas and perspectives are celebrated. This allows us to approach problems from multiple angles and ensures that our products reflect the needs of a diverse user base.</p>

          <!-- Global Reach -->
          <h4 class="mb-3">Global Reach</h4>
          <p>While we are proud of our local roots, we have a global outlook. Our products are used by clients and users from all around the world, across different industries and demographics. Whether we’re working with startups, large enterprises, or individual users, our goal is to create solutions that resonate universally and drive real-world impact.</p>

          <!-- Call to Action -->
          <div class="text-center mt-4">
          <button class="btn btn-primary" onclick="window.location.href='<?php echo base_url('home/contact'); ?>'">Contact Us</button>
          <button class="btn btn-secondary ml-2" onclick="window.location.href='<?php echo base_url('home'); ?>'">Learn More About Our Services</button>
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