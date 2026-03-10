<!DOCTYPE html>
<html>
<head>
    <meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
    <title>Store Order Invoice - <?= $order['order_number'] ?></title>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/jspdf/2.4.0/jspdf.umd.min.js"></script>
    <script src="https://cdnjs.cloudflare.com/ajax/libs/html2canvas/1.4.1/html2canvas.min.js"></script>
    <meta name="robots" content="noindex,nofollow" />
    <meta name="viewport" content="width=device-width; initial-scale=1.0;" />
    <style type="text/css">
        @import url(https://fonts.googleapis.com/css?family=Open+Sans:400,700);
        body {
            margin: 0;
            padding: 0;
            background: #e1e1e1;
        }
        .fullTable {
            width: 100%;
        }
        .fullPadding {
            width: 480px;
        }
        .col {
            width: 220px;
        }
        .hiddenMobile {
            display: block;
        }
        .visibleMobile {
            display: none;
        }
        @media only screen and (max-width: 600px) {
            .fullTable {
                width: 100% !important;
            }
            .fullPadding {
                width: 85% !important;
            }
            .col {
                width: 100% !important;
            }
            .hiddenMobile {
                display: none !important;
            }
            .visibleMobile {
                display: block !important;
            }
        }
        .print-button {
            position: fixed;
            top: 20px;
            right: 20px;
            z-index: 1000;
            background: #007bff;
            color: white;
            border: none;
            padding: 10px 20px;
            border-radius: 5px;
            cursor: pointer;
            font-size: 14px;
        }
        .print-button:hover {
            background: #0056b3;
        }
        @media print {
            .print-button {
                display: none;
            }
        }
    </style>
</head>
<body>
    <button class="print-button" onclick="downloadPDF()">
        <i class="fas fa-download"></i> Download PDF
    </button>

    <!-- Start of Invoice Content -->
    <div id="invoice-template">
        <!-- Header -->
        <table width="100%" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable">
            <tr>
                <td height="20"></td>
            </tr>
            <tr>
                <td>
                    <table width="600" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable" bgcolor="#ffffff" style="border-radius: 10px 10px 0 0;">
                        <tr class="hiddenMobile">
                            <td height="40"></td>
                        </tr>
                        <tr class="visibleMobile">
                            <td height="30"></td>
                        </tr>
                        <tr>
                            <td>
                                <table width="480" border="0" cellpadding="0" cellspacing="0" align="center" class="fullPadding">
                                    <tbody>
                                        <tr>
                                            <td>
                                                <table width="220" border="0" cellpadding="0" cellspacing="0" align="left" class="col">
                                                    <tbody>
                                                        <tr>
                                                            <td align="left" style="font-size: 11px; font-family: 'Open Sans', sans-serif; color: #5b9bd4; font-weight: bold;">
                                                                ARKNOX STORE
                                                            </td>
                                                        </tr>
                                                        <tr>
                                                            <td align="left" style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; line-height: 22px;">
                                                                Digital Products & Source Code<br>
                                                                www.arknox.com<br>
                                                                support@arknox.com
                                                            </td>
                                                        </tr>
                                                    </tbody>
                                                </table>
                                                <table width="220" border="0" cellpadding="0" cellspacing="0" align="right" class="col">
                                                    <tbody>
                                                        <tr class="hiddenMobile">
                                                            <td height="35"></td>
                                                        </tr>
                                                        <tr class="visibleMobile">
                                                            <td height="20"></td>
                                                        </tr>
                                                        <tr>
                                                            <td align="right" style="font-size: 21px; font-family: 'Open Sans', sans-serif; color: #ff6f6f; font-weight: bold;">
                                                                INVOICE
                                                            </td>
                                                        </tr>
                                                        <tr>
                                                            <td align="right" style="font-size: 11px; font-family: 'Open Sans', sans-serif; color: #646a6e;">
                                                                <?= date('F j, Y') ?>
                                                            </td>
                                                        </tr>
                                                    </tbody>
                                                </table>
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>
                            </td>
                        </tr>
                    </table>
                </td>
            </tr>
        </table>

        <!-- Order Details -->
        <table width="100%" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable">
            <tbody>
                <tr>
                    <td>
                        <table width="600" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable" bgcolor="#ffffff">
                            <tbody>
                                <tr>
                                    <td>
                                        <table width="480" border="0" cellpadding="0" cellspacing="0" align="center" class="fullPadding">
                                            <tbody>
                                                <tr>
                                                    <td height="30"></td>
                                                </tr>
                                                <tr>
                                                    <td>
                                                        <table width="220" border="0" cellpadding="0" cellspacing="0" align="left" class="col">
                                                            <tbody>
                                                                <tr>
                                                                    <td style="font-size: 11px; font-family: 'Open Sans', sans-serif; color: #5b9bd4; font-weight: bold;">
                                                                        BILL TO
                                                                    </td>
                                                                </tr>
                                                                <tr>
                                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; line-height: 22px;">
                                                                        <?= htmlspecialchars($order['first_name'] . ' ' . $order['last_name']) ?><br>
                                                                        <?= htmlspecialchars($order['email']) ?><br>
                                                                        <?php if (!empty($order['phone'])): ?>
                                                                        <?= htmlspecialchars($order['phone']) ?><br>
                                                                        <?php endif; ?>
                                                                    </td>
                                                                </tr>
                                                            </tbody>
                                                        </table>
                                                        <table width="220" border="0" cellpadding="0" cellspacing="0" align="right" class="col">
                                                            <tbody>
                                                                <tr>
                                                                    <td style="font-size: 11px; font-family: 'Open Sans', sans-serif; color: #5b9bd4; font-weight: bold;">
                                                                        ORDER DETAILS
                                                                    </td>
                                                                </tr>
                                                                <tr>
                                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; line-height: 22px;">
                                                                        Order #: <?= htmlspecialchars($order['order_number']) ?><br>
                                                                        Date: <?= date('F j, Y', strtotime($order['created_at'])) ?><br>
                                                                        Payment: <?= ucfirst($order['payment_method']) ?><br>
                                                                        Status: <?= ucfirst($order['payment_status']) ?>
                                                                    </td>
                                                                </tr>
                                                            </tbody>
                                                        </table>
                                                    </td>
                                                </tr>
                                                <tr>
                                                    <td height="30"></td>
                                                </tr>
                                            </tbody>
                                        </table>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </td>
                </tr>
            </tbody>
        </table>

        <!-- Product Details -->
        <table width="100%" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable">
            <tbody>
                <tr>
                    <td>
                        <table width="600" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable" bgcolor="#ffffff">
                            <tbody>
                                <tr>
                                    <td>
                                        <table width="480" border="0" cellpadding="0" cellspacing="0" align="center" class="fullPadding">
                                            <tbody>
                                                <tr>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; background: #f8f8f8; padding: 10px; border: 1px solid #e4e4e4;">
                                                        <strong>Product</strong>
                                                    </td>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; background: #f8f8f8; padding: 10px; border: 1px solid #e4e4e4; text-align: right;">
                                                        <strong>Amount</strong>
                                                    </td>
                                                </tr>
                                                <tr>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4;">
                                                        <?= htmlspecialchars($order['product_title']) ?>
                                                    </td>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4; text-align: right;">
                                                        ₹<?= number_format($order['price'], 2) ?>
                                                    </td>
                                                </tr>
                                                <?php if (isset($order['subtotal']) && $order['subtotal'] > 0): ?>
                                                <tr>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4;">
                                                        Subtotal
                                                    </td>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4; text-align: right;">
                                                        ₹<?= number_format($order['subtotal'], 2) ?>
                                                    </td>
                                                </tr>
                                                <?php endif; ?>
                                                <?php if (isset($order['tax_rate']) && $order['tax_rate'] > 0): ?>
                                                <tr>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4;">
                                                        Tax (<?= number_format($order['tax_rate'], 2) ?>%)
                                                    </td>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4; text-align: right;">
                                                        ₹<?= number_format($order['tax_amount'], 2) ?>
                                                    </td>
                                                </tr>
                                                <?php endif; ?>
                                                <?php if (isset($order['discount_amount']) && $order['discount_amount'] > 0): ?>
                                                <tr>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4;">
                                                        Discount
                                                    </td>
                                                    <td style="font-size: 12px; font-family: 'Open Sans', sans-serif; color: #28a745; padding: 10px; border: 1px solid #e4e4e4; text-align: right;">
                                                        -₹<?= number_format($order['discount_amount'], 2) ?>
                                                    </td>
                                                </tr>
                                                <?php endif; ?>
                                                <tr>
                                                    <td style="font-size: 14px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4; background: #f8f8f8;">
                                                        <strong>Total</strong>
                                                    </td>
                                                    <td style="font-size: 14px; font-family: 'Open Sans', sans-serif; color: #646a6e; padding: 10px; border: 1px solid #e4e4e4; text-align: right; background: #f8f8f8;">
                                                        <strong>₹<?= number_format($order['total_amount'], 2) ?></strong>
                                                    </td>
                                                </tr>
                                            </tbody>
                                        </table>
                                    </td>
                                </tr>
                                <tr>
                                    <td height="20"></td>
                                </tr>
                            </tbody>
                        </table>
                    </td>
                </tr>
            </tbody>
        </table>

        <!-- Footer -->
        <table width="100%" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable">
            <tbody>
                <tr>
                    <td>
                        <table width="600" border="0" cellpadding="0" cellspacing="0" align="center" class="fullTable" bgcolor="#ffffff" style="border-radius: 0 0 10px 10px;">
                            <tbody>
                                <tr>
                                    <td>
                                        <table width="480" border="0" cellpadding="0" cellspacing="0" align="center" class="fullPadding">
                                            <tbody>
                                                <tr>
                                                    <td style="font-size: 12px; color: #646a6e; font-family: 'Open Sans', sans-serif; line-height: 18px; vertical-align: top; text-align: center;">
                                                        <strong>Thank you for your purchase!</strong><br>
                                                        For support, please contact us at support@arknox.com
                                                    </td>
                                                </tr>
                                                <tr>
                                                    <td height="40"></td>
                                                </tr>
                                            </tbody>
                                        </table>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </td>
                </tr>
                <tr>
                    <td height="20"></td>
                </tr>
            </tbody>
        </table>
    </div>
    <!-- End of Invoice Content -->

    <!-- JavaScript for PDF Generation -->
    <script>
        function downloadPDF() {
            const invoice = document.getElementById("invoice-template");
            html2canvas(invoice, {
                scale: 2,
                useCORS: true,
                backgroundColor: null
            }).then(canvas => {
                const imgData = canvas.toDataURL("image/png");
                const pdf = new window.jspdf.jsPDF("p", "mm", "a4");
                
                const imgWidth = 190;
                const pageHeight = 297;
                const imgHeight = (canvas.height * imgWidth) / canvas.width;
                let position = 0;

                pdf.addImage(imgData, "PNG", 10, position, imgWidth - 20, imgHeight);

                if (imgHeight > pageHeight) {
                    let heightLeft = imgHeight;
                    while (heightLeft > 0) {
                        pdf.addPage();
                        position = 0;
                        heightLeft -= pageHeight;
                        pdf.addImage(imgData, "PNG", 10, position, imgWidth - 20, Math.min(heightLeft, pageHeight));
                    }
                }
                
                pdf.save("Invoice_<?= $order['order_number'] ?>.pdf");
            });
        }
    </script>
</body>
</html>
