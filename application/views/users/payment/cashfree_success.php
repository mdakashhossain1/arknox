<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Payment Success</title>
    <link href="https://cdn.jsdelivr.net/npm/tailwindcss@2.2.19/dist/tailwind.min.css" rel="stylesheet">
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
</head>
<body class="bg-gray-100">
    <div class="flex items-center justify-center min-h-screen">
        <div class="text-center">
            <div class="animate-spin rounded-full h-16 w-16 border-b-2 border-green-500 mx-auto"></div>
            <p class="mt-4 text-gray-600">Processing payment confirmation...</p>
        </div>
    </div>

    <script>
    // Show success popup when page loads
    window.addEventListener('DOMContentLoaded', function() {
        <?php if ($payment_success == '1'): ?>
            Swal.fire({
                icon: 'success',
                title: 'Payment Successful',
                html: 'Your payment was successful!<br>' +
                      '<strong>Payment ID:</strong> <?php echo htmlspecialchars($payment_id); ?><br>' +
                      '<strong>Order ID:</strong> <?php echo htmlspecialchars($order_id); ?><br>' +
                      '<strong>Amount Paid:</strong> ₹<?php echo htmlspecialchars($total_amount); ?> (including 18% GST)<br>' +
                      '<strong>Base Amount:</strong> ₹<?php echo htmlspecialchars($base_amount); ?><br>' +
                      '<strong>GST Amount:</strong> ₹<?php echo htmlspecialchars($tax_amount); ?><br>' +
                      '<strong>Payment Gateway:</strong> Cashfree<br><br>' +
                      'A confirmation email has been sent to your registered email address.',
                confirmButtonColor: '#10b981',
                confirmButtonText: 'Go to Dashboard'
            }).then(() => {
                window.location.href = '<?php echo base_url('users/pending_payment'); ?>';
            });
        <?php else: ?>
            Swal.fire({
                icon: 'error',
                title: 'Payment Failed',
                text: 'Your payment could not be processed. Please try again.',
                confirmButtonColor: '#ef4444',
                confirmButtonText: 'Try Again'
            }).then(() => {
                window.location.href = '<?php echo base_url('users/pending_payment'); ?>';
            });
        <?php endif; ?>
    });
    </script>
</body>
</html>
