<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Invoice - <?= $order['order_number'] ?></title>
    <style>
        body {
            font-family: Arial, sans-serif;
            margin: 0;
            padding: 20px;
            color: #333;
            line-height: 1.6;
        }
        .invoice-container {
            max-width: 800px;
            margin: 0 auto;
            background: white;
        }
        .header {
            border-bottom: 3px solid #F25C05;
            padding-bottom: 20px;
            margin-bottom: 30px;
        }
        .company-info {
            float: left;
            width: 50%;
        }
        .invoice-info {
            float: right;
            width: 50%;
            text-align: right;
        }
        .company-name {
            font-size: 24px;
            font-weight: bold;
            color: #F25C05;
            margin-bottom: 5px;
        }
        .company-details {
            font-size: 12px;
            color: #666;
        }
        .invoice-title {
            font-size: 28px;
            font-weight: bold;
            color: #F25C05;
            margin-bottom: 5px;
        }
        .invoice-date {
            font-size: 12px;
            color: #666;
        }
        .clearfix::after {
            content: "";
            display: table;
            clear: both;
        }
        .billing-info {
            margin: 30px 0;
        }
        .billing-section {
            float: left;
            width: 48%;
            margin-right: 4%;
        }
        .billing-section:last-child {
            margin-right: 0;
        }
        .section-title {
            font-size: 14px;
            font-weight: bold;
            color: #F25C05;
            margin-bottom: 10px;
            text-transform: uppercase;
        }
        .billing-details {
            font-size: 12px;
            line-height: 1.8;
        }
        .order-table {
            width: 100%;
            border-collapse: collapse;
            margin: 30px 0;
        }
        .order-table th {
            background-color: #f8f9fa;
            padding: 12px;
            text-align: left;
            border: 1px solid #dee2e6;
            font-weight: bold;
            color: #495057;
        }
        .order-table td {
            padding: 12px;
            border: 1px solid #dee2e6;
        }
        .text-right {
            text-align: right;
        }
        .total-row {
            background-color: #f8f9fa;
            font-weight: bold;
        }
        .amount {
            font-family: dejavusans;
        }
        .footer {
            margin-top: 40px;
            padding-top: 20px;
            border-top: 1px solid #dee2e6;
            text-align: center;
            font-size: 12px;
            color: #666;
        }
        .thank-you {
            font-size: 16px;
            font-weight: bold;
            color: #F25C05;
            margin-bottom: 10px;
        }
        .notes {
            margin: 20px 0;
            padding: 15px;
            background-color: #f8f9fa;
            border-left: 4px solid #F25C05;
        }
        .notes-title {
            font-weight: bold;
            margin-bottom: 5px;
        }
    </style>
</head>
<body>
    <div class="invoice-container">
        <!-- Header -->
        <table width="100%" cellpadding="0" cellspacing="0" style="border-bottom: 2px solid #F25C05; margin-bottom: 20px;">
            <tr>
                <td width="14%" valign="middle"><img src="<?= FCPATH ?>assets/images/invoice-logo.png" width="70"></td>
                <td width="46%" valign="middle">
                    <div class="company-name"><?= $company_name ?></div>
                    <div class="company-details">
                        <?= $company_address ?><br>
                        <?= $company_website ?><br>
                        <?= $company_email ?>
                    </div>
                </td>
                <td width="40%" valign="middle" align="right">
                    <div class="invoice-title">INVOICE</div>
                    <div class="invoice-date"><?= $invoice_date ?></div>
                </td>
            </tr>
        </table>

        <!-- Billing Information -->
        <table width="100%" cellpadding="0" cellspacing="0" style="margin-bottom: 20px;">
            <tr><td width="50%" valign="top">
                <div class="section-title">Bill To</div>
                <div class="billing-details">
                    <?= htmlspecialchars($order['first_name'] . ' ' . $order['last_name']) ?><br>
                    <?= htmlspecialchars($order['email']) ?><br>
                    <?php if (!empty($order['phone'])): ?>
                    <?= htmlspecialchars($order['phone']) ?><br>
                    <?php endif; ?>
                </div>
            </td><td width="50%" valign="top">
                <div class="section-title">Order Details</div>
                <div class="billing-details">
                    Order #: <?= htmlspecialchars($order['order_number']) ?><br>
                    Date: <?= date('F j, Y', strtotime($order['created_at'])) ?><br>
                    Payment: <?= ucfirst($order['payment_method']) ?><br>
                    Status: <?= ucfirst($order['payment_status']) ?><br>
                    <?php if (!empty($order['transaction_id'])): ?>
                    Transaction ID: <?= htmlspecialchars($order['transaction_id']) ?><br>
                    <?php endif; ?>
                    <?php if (!empty($order['razorpay_payment_id'])): ?>
                    Razorpay ID: <?= htmlspecialchars($order['razorpay_payment_id']) ?><br>
                    <?php endif; ?>
                </div>
            </td></tr>
        </table>

        <!-- Order Items -->
        <table class="order-table">
            <thead>
                <tr>
                    <th>Product</th>
                    <th class="text-right">Amount</th>
                </tr>
            </thead>
            <tbody>
                <tr>
                    <td><?= htmlspecialchars($order['product_title']) ?></td>
                    <td class="text-right amount">₹<?= number_format($order['subtotal'] ?? ($order['total_amount'] / 1.18), 2) ?></td>
                </tr>

                <tr>
                    <td>GST (<?= $order['tax_rate'] ?? '18' ?>%)</td>
                    <td class="text-right amount">₹<?= number_format($order['tax_amount'] ?? ($order['total_amount'] - ($order['total_amount'] / 1.18)), 2) ?></td>
                </tr>

                <?php if (isset($order['discount_amount']) && $order['discount_amount'] > 0): ?>
                <tr>
                    <td>Discount</td>
                    <td class="text-right amount" style="color: #28a745;">-₹<?= number_format($order['discount_amount'], 2) ?></td>
                </tr>
                <?php endif; ?>
                
                <?php if (isset($order['discount_amount']) && $order['discount_amount'] > 0): ?>
                <tr>
                    <td>Discount</td>
                    <td class="text-right amount" style="color: #28a745;">-₹<?= number_format($order['discount_amount'], 2) ?></td>
                </tr>
                <?php endif; ?>
                
                <tr class="total-row">
                    <td><strong>Total</strong></td>
                    <td class="text-right amount"><strong>₹<?= number_format($order['total_amount'], 2) ?></strong></td>
                </tr>
            </tbody>
        </table>

        <!-- Notes -->
        <div class="notes">
            <div class="notes-title">Important Information:</div>
            <ul style="margin: 5px 0; padding-left: 20px;">
                <li>This is a digital product purchase</li>
                <li>Download access is valid for 1 year from purchase date</li>
                <li>You can download the product multiple times within the access period</li>
                <li>For support, please contact us at <?= $company_email ?></li>
            </ul>
        </div>

        <!-- Footer -->
        <div class="footer">
            <div class="thank-you">Thank you for your purchase!</div>
            <p>This invoice was generated automatically by ArKnox Store system.</p>
            <p>For any questions regarding this invoice, please contact our support team.</p>
        </div>
    </div>
</body>
</html>
