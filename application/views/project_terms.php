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

                        <!-- Scope of Work -->
                        <h4 class="mb-3">1. Scope of Work</h4>
                        <p>The Developer agrees to design, develop, and deliver a fully functional App as per the
                            specifications provided by the Client. Any changes or additions to the original
                            specifications after the project has started may result in additional costs and timeline
                            adjustments, subject to mutual agreement.</p>

                        <!-- Project Timeline -->
                        <h4 class="mb-3">2. Project Timeline</h4>
                        <p>The timeline for the project will be agreed upon by both parties before development begins.
                            The Developer will make reasonable efforts to deliver the App within the specified
                            timeframe, but the timeline may be adjusted for delays caused by factors outside the
                            Developer’s control.</p>

                        <!-- Payment Terms -->
                        <h4 class="mb-3">3. Payment Terms</h4>
                        <p>The total cost of the project, payment schedule, and method of payment will be agreed upon
                            before the commencement of work. Payments will be made in installments:</p>
                        <ul>
                            <li><strong>Deposit:</strong> [Amount]% upfront to commence the project.</li>
                            <li><strong>Milestone Payments:</strong> [Amount]% on completion of each major milestone
                                (e.g., design, development, testing).</li>
                            <li><strong>Final Payment:</strong> [Amount]% before the final handover of the App.</li>
                        </ul>

                        <!-- Revisions and Changes -->
                        <h4 class="mb-3">4. Revisions and Changes</h4>
                        <p>The Developer will provide [number] rounds of revisions during the design and development
                            phase. Additional revisions outside the agreed scope will be billed at the Developer's
                            hourly rate.</p>

                        <!-- Ownership and Intellectual Property -->
                        <h4 class="mb-3">5. Ownership and Intellectual Property</h4>
                        <p>Upon full payment, the Client will own the intellectual property rights to the App, including
                            code, design, and content. The Developer retains the right to showcase the App in their
                            portfolio unless explicitly prohibited by the Client.</p>

                        <!-- Confidentiality -->
                        <h4 class="mb-3">6. Confidentiality</h4>
                        <p>Both parties agree to keep confidential any proprietary or sensitive information shared
                            during the course of the project. This obligation shall continue beyond the termination of
                            this Agreement for a period of [X] years.</p>

                        <!-- Testing and Bug Fixing -->
                        <h4 class="mb-3">7. Testing and Bug Fixing</h4>
                        <p>The Developer will conduct thorough testing to ensure the App operates as expected. The
                            Client will have [number] days to test the App and request any necessary bug fixes.</p>

                        <!-- App Store Submissions -->
                        <h4 class="mb-3">8. App Store Submissions</h4>
                        <p>The Developer will assist in submitting the App to app stores, but the Client is responsible
                            for costs associated with app store listings.</p>

                        <!-- Termination -->
                        <h4 class="mb-3">9. Termination</h4>
                        <p>Either party may terminate the Agreement if the other party breaches any term of this
                            Agreement. If the Client terminates without cause, they may be responsible for paying for
                            work completed up to the date of termination.</p>

                        <!-- Liability and Indemnification -->
                        <h4 class="mb-3">10. Liability and Indemnification</h4>
                        <p>The Developer shall not be liable for any indirect, incidental, or consequential damages
                            arising from the use of the App. The Client agrees to indemnify and hold the Developer
                            harmless from any claims related to the use of the App or any breach of this Agreement.</p>

                        <!-- Governing Law -->
                        <h4 class="mb-3">11. Governing Law</h4>
                        <p>This Agreement shall be governed by the laws of [Your Jurisdiction]. Any disputes arising
                            will be subject to the exclusive jurisdiction of the courts in [Your Jurisdiction].</p>

                        <!-- Signatures -->
                        <h4 class="mb-3">12. Signatures</h4>
                        <p>By signing below, both parties acknowledge that they have read, understood, and agreed to the
                            terms and conditions outlined in this Agreement.</p>
                    </div>
                </div>
            </div>
        </div>
    </section>


    <!-- Load Footer -->
    <?php $this->load->view('footer'); ?>

    <!-- Google reCAPTCHA -->
    <script src="https://www.google.com/recaptcha/api.js" async defer></script>


    <script src="<?php echo base_url('assets/js/sweetalert.min.js'); ?>"></script>

    <script>
        <?php if (isset($error) && $error == true): ?>
            Swal.fire({
                icon: 'error',
                title: 'Validation Error',
                text: 'Please fill in all required fields correctly!',
                confirmButtonText: 'OK',
                confirmButtonColor: '#F25C05',  // Custom color for the button
                background: '#fefefe',  // Light background color
            });
        <?php endif; ?>
    </script>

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