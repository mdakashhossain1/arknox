<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Manual Payment - Checkout</title>
    <link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <style>
        /* Custom styles for the timer if needed, though Tailwind should be sufficient */
        #timer {
            font-size: 1.8rem; /* Slightly larger font for timer */
            font-weight: bold;
        }
    </style>
</head>
<body class="bg-gray-100 py-10 min-h-screen flex items-center justify-center">

    <div class="max-w-lg w-full bg-white shadow-xl rounded-lg overflow-hidden">
        <div class="px-8 py-8">
            <h1 class="text-3xl font-bold text-gray-800 mb-6 text-center">Complete Your Payment</h1>

            <?php if (!empty($payment_instructions) && isset($payment_instructions['instructions'])): ?>
            <div class="bg-blue-50 border border-blue-200 rounded-lg p-5 mb-6">
                <h2 class="text-lg font-semibold text-blue-800 mb-3 flex items-center">
                    <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6 mr-2 text-blue-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                    </svg>
                    Payment Instructions
                </h2>
                <div class="payment-instructions text-gray-700 leading-relaxed">
                    <?php echo $payment_instructions['instructions']; ?>
                </div>
            </div>
            <?php endif; ?>
            
            <div class="bg-yellow-50 border border-yellow-200 rounded-lg p-4 mb-6 text-center">
                <h3 class="text-md font-semibold text-yellow-800 mb-2">Time Remaining to Complete Payment</h3>
                <div id="timer" class="text-yellow-900">10:00</div>
            </div>

            <div class="bg-green-50 border border-green-200 rounded-lg p-4 mb-6 flex justify-between items-center">
                <span class="text-lg font-semibold text-green-800">Amount Due:</span>
                <span class="text-2xl font-bold text-green-900"><?php echo '₹' . number_format($payment['amount'], 2); ?></span> 
                </div>

            <?php if ($this->session->flashdata('error')): ?>
            <div class="bg-red-100 border border-red-400 text-red-700 px-4 py-3 rounded relative mb-4" role="alert">
                <strong class="font-bold">Error!</strong>
                <span class="block sm:inline"><?php echo $this->session->flashdata('error'); ?></span>
            </div>
            <?php endif; ?>
            
            <?php if ($this->session->flashdata('success')): ?>
            <div class="bg-green-100 border border-green-400 text-green-700 px-4 py-3 rounded relative mb-4" role="alert">
                <strong class="font-bold">Success!</strong>
                <span class="block sm:inline"><?php echo $this->session->flashdata('success'); ?></span>
            </div>
            <?php endif; ?>

            <form id="manualPaymentForm" action="<?php echo base_url('payment/submit/'); ?>" method="POST" enctype="multipart/form-data">
                <input type="hidden" name="payment_id" value="<?php echo $payment['id']; ?>">
                <input type="hidden" name="user_id" value="<?php echo $this->session->userdata('id'); ?>">
                
                <div class="mb-4">
                    <label for="name" class="block text-gray-700 text-sm font-semibold mb-2">Your Name:</label>
                    <input type="text" id="name" name="name" 
                           class="shadow-sm appearance-none border rounded w-full py-3 px-4 text-gray-700 leading-tight focus:outline-none focus:ring-2 focus:ring-blue-500 bg-gray-100 cursor-not-allowed"
                           value="<?php echo $this->session->userdata('first_name') . ' ' . $this->session->userdata('last_name'); ?>"
                           required readonly>
                </div>

                <div class="mb-4">
                    <label for="amount_display" class="block text-gray-700 text-sm font-semibold mb-2">Payment Amount:</label>
                     <input type="text" id="amount_display" 
                           class="shadow-sm appearance-none border rounded w-full py-3 px-4 text-gray-700 leading-tight focus:outline-none focus:ring-2 focus:ring-blue-500 bg-gray-100 cursor-not-allowed"
                           value="<?php echo '₹' . number_format($payment['amount'], 2); ?>"
                           required readonly>
                    <input type="hidden" name="amount" value="<?php echo $payment['amount']; ?>">
                </div>
                
                <div class="mb-4">
                    <label for="uft_number" class="block text-gray-700 text-sm font-semibold mb-2">UFT/Transaction Number: <span class="text-red-500">*</span></label>
                    <input type="text" id="uft_number" name="uft_number" 
                           class="shadow-sm appearance-none border rounded w-full py-3 px-4 text-gray-700 leading-tight focus:outline-none focus:ring-2 focus:ring-blue-500" 
                           placeholder="Enter your transaction number" required>
                </div>
                
                <div class="mb-6">
                    <label for="screenshot" class="block text-gray-700 text-sm font-semibold mb-2">Upload Payment Screenshot: <span class="text-red-500">*</span></label>
                    <input type="file" id="screenshot" name="screenshot" 
                           class="block w-full text-sm text-gray-500
                                file:mr-4 file:py-2 file:px-4
                                file:rounded-full file:border-0
                                file:text-sm file:font-semibold
                                file:bg-blue-50 file:text-blue-700
                                hover:file:bg-blue-100"
                           accept=".jpg,.jpeg,.png,.gif,.webp" required> <p class="text-xs text-gray-500 mt-2">Accepted formats: JPG, PNG, GIF, WEBP (Max: 2MB)</p>
                </div>
                
                <button type="submit" id="submitPaymentBtn" 
                        class="w-full bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 px-4 rounded focus:outline-none focus:shadow-outline transform transition duration-150 hover:scale-105">
                    Submit Payment Proof
                </button>
            </form>
        </div>
    </div>

    <script>
        // Timer Logic
        const timerDisplay = document.getElementById('timer');
        const submitButton = document.getElementById('submitPaymentBtn');
        let timeLeft = 600; // 10 minutes in seconds
        let timerInterval; // Variable to hold the interval ID

        function formatTime(seconds) {
            const minutes = Math.floor(seconds / 60);
            const remainingSeconds = seconds % 60;
            const formattedMinutes = String(minutes).padStart(2, '0');
            const formattedSeconds = String(remainingSeconds).padStart(2, '0');
            return `${formattedMinutes}:${formattedSeconds}`;
        }

        function startTimer() {
            timerInterval = setInterval(() => {
                timeLeft--;

                if (timeLeft >= 0) {
                    timerDisplay.textContent = formatTime(timeLeft);
                    if (timeLeft <= 60) { // Change color for the last minute
                         timerDisplay.classList.add('text-red-600');
                         timerDisplay.classList.remove('text-yellow-900'); // Remove initial color
                    }
                } else {
                    clearInterval(timerInterval);
                    timerDisplay.textContent = 'Time Expired';
                    timerDisplay.classList.remove('text-red-600', 'text-yellow-900'); // Ensure colors are removed
                    timerDisplay.classList.add('text-gray-500');
                    
                    // Disable form elements
                    const form = document.getElementById('manualPaymentForm');
                    const inputs = form.querySelectorAll('input, button');
                     inputs.forEach(input => input.disabled = true);
                     
                     // Update button appearance
                     submitButton.textContent = 'Time Expired - Cannot Submit';
                     submitButton.classList.remove('bg-blue-600', 'hover:bg-blue-700', 'transform', 'transition', 'duration-150', 'hover:scale-105');
                     submitButton.classList.add('bg-gray-400', 'cursor-not-allowed');
                     submitButton.disabled = true; // Explicitly disable button
                     
                    Swal.fire({
                        icon: 'warning',
                        title: 'Time Expired',
                        text: 'The time limit to complete this payment has expired. Please start the process again if needed.',
                        allowOutsideClick: false,
                        showCancelButton: false,
                        confirmButtonText: 'OK'
                    }); // No redirect here, just inform the user
                }
            }, 1000);
        }

        // Start the timer when the page loads
        startTimer();


        // Form Submission Logic (using Fetch API and SweetAlert2)
        document.getElementById('manualPaymentForm').onsubmit = function(e) {
            e.preventDefault();

            // Check if timer has expired before submitting
            if (timeLeft < 0) {
                 Swal.fire({
                    icon: 'warning',
                    title: 'Cannot Submit',
                    text: 'The time limit has expired.',
                });
                return false; // Prevent submission
            }
            
            // Basic form validation (redundant due to 'required' but good as a fallback)
            const uftNumber = document.getElementById('uft_number').value.trim();
            const screenshotInput = document.getElementById('screenshot');
            const screenshot = screenshotInput.files[0];
            const maxSize = 2 * 1024 * 1024; // 2MB

            if (!uftNumber) {
                Swal.fire({
                    icon: 'error',
                    title: 'Validation Error',
                    text: 'Please enter your UFT/Transaction Number',
                });
                return false;
            }
            
            if (!screenshot) {
                Swal.fire({
                    icon: 'error',
                    title: 'Validation Error',
                    text: 'Please upload a screenshot of your payment',
                });
                return false;
            }

             // File size validation check again on submit (good practice)
            if (screenshot.size > maxSize) {
                 Swal.fire({
                    icon: 'error',
                    title: 'File Too Large',
                    text: 'The uploaded file exceeds the maximum size of 2MB.',
                });
                screenshotInput.value = ''; // Clear the file input
                return false;
            }
            
            const formData = new FormData(this);
            
            // Show loading indicator
            Swal.fire({
                title: 'Processing Payment',
                text: 'Please wait while we submit your payment proof...',
                allowOutsideClick: false,
                didOpen: () => {
                    Swal.showLoading();
                }
            });
            
            fetch(this.action, {
                method: 'POST',
                body: formData
            })
            .then(response => {
                // Check if response is not OK (e.g., 404, 500)
                if (!response.ok) {
                    // Attempt to read error message from body if available
                     return response.text().then(text => { throw new Error('Network response was not ok: ' + response.status + ' - ' + text); });
                }
                return response.json(); // Assuming your server returns JSON
            })
            .then(data => {
                Swal.close(); // Close loading dialog

                if (data.success) {
                    // Stop the timer as payment is submitted
                    clearInterval(timerInterval); 

                    Swal.fire({
                        icon: 'success',
                        title: 'Thank You!',
                        text: data.message || 'Your payment has been successfully submitted for verification.',
                    }).then(() => {
                        // Redirect to the pending payments page on success
                        window.location.href = "<?php echo base_url('users/pending_payment'); ?>";
                    });
                } else {
                    Swal.fire({
                        icon: 'error',
                        title: 'Error',
                        text: data.message || 'There was an error processing your payment. Please try again.',
                    });
                }
            })
            .catch(err => {
                Swal.close(); // Close loading dialog
                console.error('Fetch Error:', err); // Log error for debugging
                Swal.fire({
                    icon: 'error',
                    title: 'Submission Failed',
                    text: 'An unexpected error occurred: ' + err.message + '. Please try again.',
                });
            });
        };
        
        // File size validation on file selection
        document.getElementById('screenshot').onchange = function() {
            const fileInput = this;
            const maxSize = 2 * 1024 * 1024; // 2MB
            
            if (fileInput.files.length > 0) {
                const fileSize = fileInput.files[0].size;
                if (fileSize > maxSize) {
                    Swal.fire({
                        icon: 'error',
                        title: 'File Too Large',
                        text: 'The uploaded file exceeds the maximum size of 2MB.',
                    });
                    fileInput.value = ''; // Clear the file input
                }
            }
        };

        // Optional: Clear timer if the user navigates away
        window.addEventListener('beforeunload', () => {
            clearInterval(timerInterval);
        });

    </script>
</body>
</html>