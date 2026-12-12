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
</head>
<body>

    <!-- Load navigation menu -->
    <?php $this->load->view('head'); ?>



    <!-- FAQ-Section start -->
    <section class="row_am faq_section mt-5 mb-5">
        <div class="container">
            <div class="section_title" data-aos="fade-up" data-aos-duration="1500" data-aos-delay="300">
                <h2 class="text-center mb-2"
                    style="color: var(--primary-color); font-weight: bold; font-family: 'Karla', sans-serif; font-size: 1.1rem; line-height: 1.5;">
                    FAQ - Frequently Asked Questions
                </h2>
                <p>Welcome to our FAQ section! Here, you'll find answers to some of the most common questions we receive.</p>
            </div>

            <div class="faq_panel">
                <div class="accordion" id="accordionExample">

                    <!-- Loop through FAQs dynamically -->
                    <?php if (!empty($faqs)) : ?>
                        <?php foreach ($faqs as $index => $faq) : ?>
                            <div class="card" data-aos="fade-up" data-aos-duration="1500">
                                <div class="card-header" id="heading<?php echo $index; ?>">
                                    <h2 class="mb-0">
                                        <button class="btn btn-link d-flex justify-content-between align-items-center w-100"
                                                type="button" data-bs-toggle="collapse" data-bs-target="#collapse<?php echo $index; ?>"
                                                aria-expanded="<?php echo $index === 0 ? 'true' : 'false'; ?>"
                                                aria-controls="collapse<?php echo $index; ?>">
                                            <?php echo $faq->question; ?>
                                            <i class="icon_faq fas fa-plus"></i>
                                        </button>
                                    </h2>
                                </div>
                                <div id="collapse<?php echo $index; ?>"
                                     class="collapse <?php echo $index === 0 ? 'show' : ''; ?>"
                                     aria-labelledby="heading<?php echo $index; ?>"
                                     data-bs-parent="#accordionExample">
                                    <div class="card-body">
                                        <p><?php echo $faq->answer; ?></p>
                                    </div>
                                </div>
                            </div>
                        <?php endforeach; ?>
                    <?php else : ?>
                        <p>No FAQs available at the moment.</p>
                    <?php endif; ?>

                </div>
            </div>
        </div>
    </section>
    <!-- FAQ-Section end -->

    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>

    <script src="<?php echo base_url('assets/js/sweetalert.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/jquery-3.6.0.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/bootstrap.bundle.min.js'); ?>"></script>
    <script src="<?php echo base_url('assets/js/main.js'); ?>"></script>

</body>
</html>
