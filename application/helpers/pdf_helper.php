<?php
defined('BASEPATH') OR exit('No direct script access allowed');

if (!function_exists('generate_store_invoice_pdf')) {
    /**
     * Generate PDF invoice for store orders
     *
     * @param array $order Order details
     * @param string $save_path Optional path to save the PDF file
     * @param string $template_type Template type: 'store' or 'project'
     * @return string|false Path to generated PDF file or false on failure
     */
    function generate_store_invoice_pdf($order, $save_path = null, $template_type = 'store') {
        $CI =& get_instance();
        
        try {
            // Load required libraries
            $CI->load->library('parser');
            
            // Determine template and company info based on type
            if ($template_type === 'project') {
                $template_name = 'invoices/project_invoice_template';
                $company_name = 'ArKnox Technology';
                $company_address = 'Custom Project Development';
            } else {
                $template_name = 'invoices/store_invoice_template';
                $company_name = 'ArKnox Store';
                $company_address = 'Digital Products & Source Code';
            }

            // Prepare data for the invoice template
            $data = [
                'order' => $order,
                'order_id' => $order['id'],
                'company_name' => $company_name,
                'company_address' => $company_address,
                'company_website' => 'www.arknox.com',
                'company_email' => 'support@arknox.com',
                'invoice_date' => date('F j, Y'),
                'due_date' => date('F j, Y', strtotime('+30 days'))
            ];

            // Generate HTML content for the invoice
            $html_content = $CI->parser->parse($template_name, $data, true);
            
            if (empty($html_content)) {
                log_message('error', 'Failed to generate HTML content for invoice');
                return false;
            }
            
            // If no save path provided, create one in temp directory
            if (!$save_path) {
                $temp_dir = sys_get_temp_dir();
                $filename = 'invoice_' . $order['order_number'] . '_' . time() . '.pdf';
                $save_path = $temp_dir . DIRECTORY_SEPARATOR . $filename;
            }
            
            // Use TCPDF or similar library to generate PDF
            // For now, we'll use a simple HTML to PDF conversion
            $pdf_content = generate_pdf_from_html($html_content, $order['order_number']);
            
            if ($pdf_content && file_put_contents($save_path, $pdf_content)) {
                log_message('info', 'PDF invoice generated successfully: ' . $save_path);
                return $save_path;
            } else {
                log_message('error', 'Failed to save PDF invoice to: ' . $save_path);
                return false;
            }
            
        } catch (Exception $e) {
            log_message('error', 'Exception in generate_store_invoice_pdf: ' . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('generate_project_invoice_pdf')) {
    /**
     * Generate PDF invoice for project payments
     *
     * @param array $order Order details
     * @param string $save_path Optional path to save the PDF file
     * @return string|false Path to generated PDF file or false on failure
     */
    function generate_project_invoice_pdf($order, $save_path = null) {
        return generate_store_invoice_pdf($order, $save_path, 'project');
    }
}

if (!function_exists('project_payment_invoice_data')) {
    /** Invoice fields for one paid payment period. $payment['amount'] already includes GST once paid. */
    function project_payment_invoice_data($user, $payment, $tax_rate, $transaction_id, $title = 'Project Payment', $gateway = 'razorpay') {
        $base_amount = $payment['amount'] / (1 + $tax_rate / 100);
        return [
            'id' => $payment['id'],
            'order_number' => 'PAY-' . str_pad($payment['id'], 6, '0', STR_PAD_LEFT),
            'first_name' => $user['first_name'],
            'last_name' => $user['last_name'],
            'email' => $user['email'],
            'phone' => $user['phone'] ?? '',
            'product_title' => $title,
            'price' => $base_amount,
            'subtotal' => $base_amount,
            'tax_rate' => $tax_rate,
            'tax_amount' => $payment['amount'] - $base_amount,
            'total_amount' => $payment['amount'],
            'payment_method' => $gateway,
            'payment_status' => 'completed',
            'created_at' => $payment['last_payment_date'] ?? date('Y-m-d H:i:s'),
            'transaction_id' => $transaction_id,
            'razorpay_payment_id' => $transaction_id,
        ];
    }
}

if (!function_exists('generate_pdf_from_html')) {
    /**
     * Convert HTML to PDF using available libraries
     *
     * @param string $html HTML content
     * @param string $filename Base filename for the PDF
     * @return string|false PDF content or false on failure
     */
    function generate_pdf_from_html($html, $filename = 'invoice') {
        $CI =& get_instance();
        
        try {
            // Check if TCPDF is available
            if (class_exists('TCPDF')) {
                return generate_pdf_with_tcpdf($html, $filename);
            }
            
            // Check if mPDF is available
            if (class_exists('Mpdf\Mpdf')) {
                return generate_pdf_with_mpdf($html, $filename);
            }
            
            // Fallback: Use DomPDF if available
            if (class_exists('Dompdf\Dompdf')) {
                return generate_pdf_with_dompdf($html, $filename);
            }
            
            // If no PDF library is available, create a simple text-based PDF
            log_message('warning', 'No PDF library available, creating simple PDF');
            return create_simple_pdf($html, $filename);
            
        } catch (Exception $e) {
            log_message('error', 'Exception in generate_pdf_from_html: ' . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('generate_pdf_with_tcpdf')) {
    /**
     * Generate PDF using TCPDF library
     */
    function generate_pdf_with_tcpdf($html, $filename) {
        try {
            // Create new PDF document
            $pdf = new TCPDF('P', 'mm', 'A4', true, 'UTF-8', false);

            // Set document information
            $pdf->SetCreator('ArKnox Store');
            $pdf->SetAuthor('ArKnox Store');
            $pdf->SetTitle('Invoice - ' . $filename);
            $pdf->SetSubject('Store Order Invoice');

            // Remove default header/footer
            $pdf->setPrintHeader(false);
            $pdf->setPrintFooter(false);

            // Set margins
            $pdf->SetMargins(15, 15, 15);
            $pdf->SetAutoPageBreak(TRUE, 15);

            // Set image scale factor
            $pdf->setImageScale(PDF_IMAGE_SCALE_RATIO);

            // Add a page
            $pdf->AddPage();

            // Set font to DejaVu Sans which supports rupee symbol (₹)
            // If dejavusans is not available, it will fall back to freesans
            try {
                $pdf->SetFont('dejavusans', '', 10);
            } catch (Exception $font_error) {
                // Fallback to freesans if dejavusans is not available
                try {
                    $pdf->SetFont('freesans', '', 10);
                } catch (Exception $font_error2) {
                    // Last resort: use helvetica and replace rupee with Rs.
                    $pdf->SetFont('helvetica', '', 10);
                    $html = str_replace('₹', 'Rs. ', $html);
                    log_message('warning', 'Using helvetica font with Rs. prefix instead of rupee symbol');
                }
            }

            // Write HTML content
            $pdf->writeHTML($html, true, false, true, false, '');

            // Return PDF content as string
            return $pdf->Output('', 'S');

        } catch (Exception $e) {
            log_message('error', 'TCPDF error: ' . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('generate_pdf_with_mpdf')) {
    /**
     * Generate PDF using mPDF library
     */
    function generate_pdf_with_mpdf($html, $filename) {
        try {
            $mpdf = new \Mpdf\Mpdf([
                'mode' => 'utf-8',
                'format' => 'A4',
                'margin_left' => 15,
                'margin_right' => 15,
                'margin_top' => 15,
                'margin_bottom' => 15,
                'default_font' => 'dejavusans',  // Use DejaVu Sans for rupee symbol support
                'autoScriptToLang' => true,
                'autoLangToFont' => true
            ]);

            $mpdf->SetTitle('Invoice - ' . $filename);
            $mpdf->SetAuthor('ArKnox Store');
            $mpdf->WriteHTML($html);

            return $mpdf->Output('', 'S');

        } catch (Exception $e) {
            log_message('error', 'mPDF error: ' . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('generate_pdf_with_dompdf')) {
    /**
     * Generate PDF using DomPDF library
     */
    function generate_pdf_with_dompdf($html, $filename) {
        try {
            // Configure DomPDF options
            $options = new \Dompdf\Options();
            $options->set('isHtml5ParserEnabled', true);
            $options->set('isRemoteEnabled', true);
            $options->set('defaultFont', 'DejaVu Sans');  // Use DejaVu Sans for rupee symbol

            $dompdf = new \Dompdf\Dompdf($options);

            // Add CSS for better font rendering
            $html_with_style = '<style>body { font-family: DejaVu Sans, sans-serif; }</style>' . $html;

            $dompdf->loadHtml($html_with_style);
            $dompdf->setPaper('A4', 'portrait');
            $dompdf->render();

            return $dompdf->output();

        } catch (Exception $e) {
            log_message('error', 'DomPDF error: ' . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('create_simple_pdf')) {
    /**
     * Create a simple PDF without external libraries
     * This is a basic fallback that creates a minimal PDF structure
     */
    function create_simple_pdf($html, $filename) {
        try {
            // Strip HTML tags and create plain text content
            $text_content = strip_tags($html);
            $text_content = html_entity_decode($text_content);
            
            // Create basic PDF structure
            $pdf_content = "%PDF-1.4\n";
            $pdf_content .= "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n";
            $pdf_content .= "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n";
            $pdf_content .= "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n";
            $pdf_content .= "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n";
            
            // Add content stream
            $stream = "BT\n/F1 12 Tf\n50 750 Td\n";
            $lines = explode("\n", wordwrap($text_content, 80));
            $y_position = 750;
            
            foreach ($lines as $line) {
                if ($y_position < 50) break; // Prevent overflow
                $stream .= "(" . addslashes($line) . ") Tj\n";
                $stream .= "0 -15 Td\n";
                $y_position -= 15;
            }
            $stream .= "ET\n";
            
            $pdf_content .= "5 0 obj\n<< /Length " . strlen($stream) . " >>\nstream\n" . $stream . "endstream\nendobj\n";
            $pdf_content .= "xref\n0 6\n0000000000 65535 f \n0000000010 00000 n \n0000000053 00000 n \n0000000125 00000 n \n0000000348 00000 n \n0000000409 00000 n \n";
            $pdf_content .= "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n" . (strlen($pdf_content) + 50) . "\n%%EOF\n";
            
            return $pdf_content;
            
        } catch (Exception $e) {
            log_message('error', 'Simple PDF creation error: ' . $e->getMessage());
            return false;
        }
    }
}

if (!function_exists('cleanup_temp_pdf')) {
    /**
     * Clean up temporary PDF files
     *
     * @param string $file_path Path to the PDF file to delete
     * @return bool Success status
     */
    function cleanup_temp_pdf($file_path) {
        try {
            if (file_exists($file_path)) {
                return unlink($file_path);
            }
            return true;
        } catch (Exception $e) {
            log_message('error', 'Failed to cleanup temp PDF: ' . $e->getMessage());
            return false;
        }
    }
}
?>
