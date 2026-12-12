<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="">
    <meta name="author" content="">

    <title>New Project Order</title>
    <?php $this->load->view('admin/adminheadertop'); ?>

    <!-- Custom fonts and styles -->
    <link
        href="https://fonts.googleapis.com/css?family=Nunito:200,200i,300,300i,400,400i,600,600i,700,700i,800,800i,900,900i"
        rel="stylesheet">

    <!-- SweetAlert CSS -->
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">

    <!-- Font Awesome -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">

    <!-- SB Admin 2 CSS -->
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">

    <!-- DataTables CSS -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.css" rel="stylesheet">

    <style>
        /* (Optional) Some minor spacing or styling */
        .payment-entry {
            border: 1px solid #ddd;
            padding: 10px;
            margin-bottom: 5px;
            border-radius: 4px;
        }

        .payment-label {
            min-width: 140px;
        }

        /* Enhanced Modal Styling */
        .modal-xl {
            max-width: 1200px;
        }

        .payment-period-card {
            transition: all 0.3s ease;
            border-left: 4px solid #007bff;
        }

        .payment-period-card:hover {
            box-shadow: 0 4px 8px rgba(0,0,0,0.1);
            transform: translateY(-2px);
        }

        .payment-period-card .card-header {
            background-color: #f8f9fa;
            border-bottom: 1px solid #dee2e6;
        }

        .border-left-primary {
            border-left: 4px solid #007bff !important;
        }

        .border-left-success {
            border-left: 4px solid #28a745 !important;
        }

        .border-left-warning {
            border-left: 4px solid #ffc107 !important;
        }

        .border-left-danger {
            border-left: 4px solid #dc3545 !important;
        }

        /* Scrollable card bodies */
        .card-body {
            scrollbar-width: thin;
            scrollbar-color: #007bff #f1f1f1;
        }

        .card-body::-webkit-scrollbar {
            width: 6px;
        }

        .card-body::-webkit-scrollbar-track {
            background: #f1f1f1;
            border-radius: 3px;
        }

        .card-body::-webkit-scrollbar-thumb {
            background: #007bff;
            border-radius: 3px;
        }

        .card-body::-webkit-scrollbar-thumb:hover {
            background: #0056b3;
        }

        /* Button group styling */
        .btn-group .btn {
            border-radius: 0.25rem;
        }

        .btn-group .btn:not(:last-child) {
            margin-right: 2px;
        }

        /* Status badge styling */
        .badge-success {
            background-color: #28a745;
        }

        .badge-warning {
            background-color: #ffc107;
            color: #212529;
        }

        .badge-danger {
            background-color: #dc3545;
        }

        /* Empty state styling */
        .empty-state {
            text-align: center;
            padding: 40px 20px;
            color: #6c757d;
        }

        .empty-state i {
            font-size: 3rem;
            margin-bottom: 1rem;
            opacity: 0.5;
        }

        /* Balance summary styling */
        .balance-summary {
            background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
            border-radius: 8px;
            padding: 15px;
            margin-bottom: 15px;
        }

        .balance-item {
            text-align: center;
            padding: 10px;
        }

        .balance-item small {
            display: block;
            font-size: 0.75rem;
            text-transform: uppercase;
            letter-spacing: 0.5px;
            margin-bottom: 5px;
        }

        .balance-amount {
            font-size: 1.1rem;
            font-weight: 700;
            transition: all 0.3s ease;
        }

        .balance-amount.pulse {
            animation: pulse 0.5s ease-in-out;
        }

        @keyframes pulse {
            0% { transform: scale(1); }
            50% { transform: scale(1.05); }
            100% { transform: scale(1); }
        }
    </style>
</head>

<body id="page-top">

    <div id="wrapper">
        <!-- Sidebar -->
        <?php $this->load->view('admin/sidebar'); ?>
        <!-- End of Sidebar -->

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <!-- Top Navbar -->
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">New Project Order</h1>
                    <p class="mb-4">Enter details for a new project order and generate a payment schedule.</p>

                    <!-- FORM START -->
                    <form id="projectForm" method="post" enctype="multipart/form-data">
                        <div class="card shadow mb-4">
                            <div class="card-header py-3">
                                <h6 class="m-0 font-weight-bold text-primary">Project Order Details</h6>
                            </div>
                            <div class="card-body">
                                <!-- Basic Information -->
                                <div class="form-row">
                                    <div class="form-group col-md-6">
                                        <label>Username</label>
                                        <input type="text" class="form-control" id="username_input">
                                    </div>
                                    <div class="form-group col-md-6">
                                        <label>User ID</label>
                                        <input type="text" class="form-control" name="user_id" id="user_id_input"
                                            required>
                                    </div>
                                </div>

                                <div class="form-row">
                                    <div class="form-group col-md-6">
                                        <label>Project Name</label>
                                        <input type="text" class="form-control" name="project_name" required>
                                    </div>
                                </div>

                                <div class="form-row">
                                    <div class="form-group col-md-6">
                                        <label>Project Purpose</label>
                                        <textarea class="form-control" name="project_purpose" rows="3"
                                            required></textarea>
                                    </div>
                                    <div class="form-group col-md-6">
                                        <label>Project Status</label>
                                        <select class="form-control" name="project_status" id="project_status" required>
                                            <option value="active">Active</option>
                                            <option value="inactive">Inactive</option>
                                            <option value="pending">Pending</option>
                                            <option value="hold">Hold</option>
                                        </select>
                                        <textarea class="form-control mt-2 d-none" id="hold_note" name="hold_note"
                                            placeholder="Enter reason for hold"></textarea>
                                    </div>
                                </div>

                                <div class="form-row">
                                    <div class="form-group col-md-6">
                                        <label>Project Start Date</label>
                                        <input type="date" class="form-control" name="project_start_date" required>
                                    </div>
                                    <div class="form-group col-md-6">
                                        <label>Project End Date</label>
                                        <input type="date" class="form-control" name="project_end_date" required>
                                    </div>
                                </div>

                                <!-- Payment / Price Section -->
                                <div class="form-row">
                                    <div class="form-group col-md-6">
                                        <label>Project Price</label>
                                        <div class="input-group">
                                            <div class="input-group-prepend">
                                                <span class="input-group-text">₹</span>
                                            </div>
                                            <input type="text" class="form-control" id="project_price_display"
                                                placeholder="Enter amount (e.g., 1,00,000)" autocomplete="off">
                                            <input type="hidden" id="project_price" name="project_price" required>
                                        </div>
                                        <small class="form-text text-muted">Amount will be formatted automatically (e.g., ₹1,00,000)</small>
                                    </div>
                                    <div class="form-group col-md-6">
                                        <label>Mode of Payment</label>
                                        <select class="form-control" name="mode_of_payment" id="mode_of_payment"
                                            required>
                                            <option value="cash">Cash</option>
                                            <option value="cheque">Cheque</option>
                                            <option value="upi">UPI</option>
                                            <option value="bank_transfer">Bank Transfer</option>
                                            <option value="paypal">PayPal</option>
                                            <option value="btc">Bitcoin</option>
                                            <option value="others">Others</option>
                                        </select>
                                        <input type="text" class="form-control mt-2 d-none" id="custom_payment_method"
                                            name="custom_payment_method" placeholder="Enter custom payment method">
                                    </div>
                                </div>

                                <div class="form-group">
                                    <label>Payment Structure</label>
                                    <textarea class="form-control" name="payment_structure" rows="3"
                                        required></textarea>
                                </div>

                                <div class="form-group">
                                    <div class="custom-control custom-switch">
                                        <input type="hidden" name="gst_applicable" value="0">
                                        <input type="checkbox" class="custom-control-input" id="gstApplicable" name="gst_applicable" value="1" checked>
                                        <label class="custom-control-label" for="gstApplicable">Collect 18% GST on this project's payments</label>
                                    </div>
                                </div>

                                <!-- Generate Payment Schedule -->
                                <div class="form-group">
                                    <label>Payment Period</label>
                                    <div class="form-row">
                                        <div class="form-group col-md-4">
                                            <select class="form-control" name="period_type" id="period_type" required>
                                                <option value="weeks">Weeks</option>
                                                <option value="days">Days</option>
                                                <option value="months">Months</option>
                                            </select>
                                        </div>
                                        <div class="form-group col-md-4">
                                            <input type="number" min="1" class="form-control" id="number_of_intervals"
                                                placeholder="No. of installments" required>
                                        </div>
                                        <div class="form-group col-md-4">
                                            <button type="button" id="generate_payment_schedule"
                                                class="btn btn-primary">
                                                Generate Payment Schedule
                                            </button>
                                        </div>
                                    </div>
                                    <!-- Auto-generated payment rows go here -->
                                    <div id="payment-period-container"></div>
                                </div>

                            </div>
                            <div class="card-footer">
                                <button type="submit" class="btn btn-success">Save Project Order</button>
                            </div>
                        </div>
                    </form>
                    <!-- FORM END -->
                </div>

                <!-- Display Existing Project Orders -->
                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Project Orders</h1>
                    <p class="mb-4">Below is the list of project orders.</p>

                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Project Orders Data</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="projectsTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>User ID</th>
                                            <th>Project Name</th>
                                            <th>Start Date</th>
                                            <th>End Date</th>
                                            <th>Status</th>
                                            <th>Price</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php if (isset($projects) && is_array($projects)): ?>
                                            <?php foreach ($projects as $project): ?>
                                                <tr>
                                                    <td><?php echo $project['id']; ?></td>
                                                    <td><?php echo $project['user_id']; ?></td>
                                                    <td><?php echo $project['project_name']; ?></td>
                                                    <td><?php echo $project['project_start_date']; ?></td>
                                                    <td><?php echo $project['project_end_date']; ?></td>
                                                    <td><?php echo $project['project_status']; ?></td>
                                                    <td>₹<?php echo number_format($project['project_price'], 0, '.', ','); ?></td>
                                                    <td>
                                                        <button class="delete-project btn btn-sm btn-danger delete-btn mr-1"
                                                            data-id="<?= $project['id'] ?>" title="Delete Project">
                                                            <i class="fa fa-trash"></i>
                                                        </button>
                                                        <!-- Edit Icon -->
                                                        <a href="javascript:void(0);" class="edit-project btn btn-sm btn-warning"
                                                            data-id="<?= $project['id']; ?>" title="Edit Project">
                                                            <i class="fa fa-edit"></i>
                                                        </a>
                                                    </td>
                                                </tr>
                                            <?php endforeach; ?>
                                        <?php endif; ?>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Edit Project Modal -->
                <div class="modal fade" id="editProjectModal" tabindex="-1" role="dialog"
                    aria-labelledby="editProjectModalLabel" aria-hidden="true">
                    <div class="modal-dialog modal-xl" role="document">
                        <div class="modal-content">
                            <form id="editProjectForm" action="<?= base_url('admin/update_project_order'); ?>"
                                method="post" enctype="multipart/form-data">
                                <div class="modal-header">
                                    <h5 class="modal-title" id="editProjectModalLabel">Edit Project</h5>
                                    <button type="button" class="close" data-dismiss="modal" aria-label="Close">
                                        <span aria-hidden="true">&times;</span>
                                    </button>
                                </div>
                                <div class="modal-body">
                                    <div class="row">
                                        <!-- Left Column: Project Details -->
                                        <div class="col-md-6">
                                            <div class="card h-100">
                                                <div class="card-header">
                                                    <h6 class="mb-0 text-primary">
                                                        <i class="fas fa-project-diagram"></i> Project Details
                                                    </h6>
                                                </div>
                                                <div class="card-body" style="max-height: 600px; overflow-y: auto;">
                                                    <input type="hidden" name="project_id" id="editProjectId">

                                                    <div class="form-group">
                                                        <label for="editProjectName">Project Name</label>
                                                        <input type="text" class="form-control" name="project_name" id="editProjectName" required>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editProjectPurpose">Project Purpose</label>
                                                        <input type="text" class="form-control" name="project_purpose" id="editProjectPurpose" required>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editProjectStatus">Project Status</label>
                                                        <select class="form-control" name="project_status" id="editProjectStatus" required>
                                                            <option value="" disabled selected>Select</option>
                                                            <option value="pending">Pending</option>
                                                            <option value="success">Success</option>
                                                            <option value="hold">Hold</option>
                                                        </select>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editHoldNote">Hold Note</label>
                                                        <input type="text" class="form-control" name="hold_note" id="editHoldNote">
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editProjectStartDate">Project Start Date</label>
                                                        <input type="date" class="form-control" name="project_start_date" id="editProjectStartDate" required>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editProjectEndDate">Project End Date</label>
                                                        <input type="date" class="form-control" name="project_end_date" id="editProjectEndDate" required>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editProjectPrice">Project Price</label>
                                                        <div class="input-group">
                                                            <div class="input-group-prepend">
                                                                <span class="input-group-text">₹</span>
                                                            </div>
                                                            <input type="text" class="form-control" id="editProjectPrice_display" placeholder="Enter amount (e.g., 1,00,000)" autocomplete="off">
                                                            <input type="hidden" name="project_price" id="editProjectPrice" required>
                                                        </div>
                                                        <small class="form-text text-muted">Amount will be formatted automatically</small>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editModeOfPayment">Mode of Payment</label>
                                                        <input type="text" class="form-control" name="mode_of_payment" id="editModeOfPayment" required>
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editCustomPaymentMethod">Custom Payment Method</label>
                                                        <input type="text" class="form-control" name="custom_payment_method" id="editCustomPaymentMethod">
                                                    </div>

                                                    <div class="form-group">
                                                        <label for="editPaymentStructure">Payment Structure</label>
                                                        <input type="text" class="form-control" name="payment_structure" id="editPaymentStructure" required>
                                                    </div>

                                                    <div class="form-group">
                                                        <div class="custom-control custom-switch">
                                                            <input type="hidden" name="gst_applicable" value="0">
                                                            <input type="checkbox" class="custom-control-input" id="editGstApplicable" name="gst_applicable" value="1" checked>
                                                            <label class="custom-control-label" for="editGstApplicable">Collect 18% GST on this project's payments</label>
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <!-- Right Column: Payment Schedule -->
                                        <div class="col-md-6">
                                            <div class="card h-100">
                                                <div class="card-header d-flex justify-content-between align-items-center">
                                                    <h6 class="mb-0 text-success">
                                                        <i class="fas fa-money-bill-wave"></i> Payment Schedule
                                                    </h6>
                                                    <button type="button" class="btn btn-sm btn-success" id="addPaymentPeriod">
                                                        <i class="fas fa-plus"></i> Add Payment
                                                    </button>
                                                </div>

                                                <!-- Balance Summary -->
                                                <div class="card-body border-bottom bg-light py-2">
                                                    <div class="row text-center">
                                                        <div class="col-4">
                                                            <small class="text-muted">Project Total</small>
                                                            <div class="font-weight-bold text-primary" id="projectTotalAmount">₹0</div>
                                                        </div>
                                                        <div class="col-4">
                                                            <small class="text-muted">Payments Total</small>
                                                            <div class="font-weight-bold text-success" id="paymentsTotalAmount">₹0</div>
                                                        </div>
                                                        <div class="col-4">
                                                            <small class="text-muted">Balance</small>
                                                            <div class="font-weight-bold" id="balanceAmount">₹0</div>
                                                        </div>
                                                    </div>
                                                </div>

                                                <div class="card-body" style="max-height: 500px; overflow-y: auto;">
                                                    <div id="paymentPeriodsContainer">
                                                        <!-- Payment periods will be loaded here -->
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                                <div class="modal-footer">
                                    <button type="button" class="btn btn-secondary" data-dismiss="modal">Close</button>
                                    <button type="submit" class="btn btn-primary">Save Project Details</button>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>
                <!-- End Edit Modal -->

            </div>

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

    <!-- Scroll to Top Button-->
    <a class="scroll-to-top rounded" href="#page-top"><i class="fas fa-angle-up"></i></a>

    <!-- SweetAlert JS -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
    <!-- jQuery -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <!-- Bootstrap JS -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
    <!-- jQuery Easing -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>
    <!-- SB Admin 2 JS -->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>
    <!-- DataTables JS -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
    <!-- DataTables Demo JS -->
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/datatables-demo.js"></script>

    <!-- Custom Script -->
    <script>
        $(document).ready(function () {
            console.log('Document ready - Payment period management loaded'); // Debug log

            // If user_id is passed in the URL, auto-fill it
            const urlParams = new URLSearchParams(window.location.search);
            const userIdFromUrl = urlParams.get('user_id');
            if (userIdFromUrl) {
                $('input[name="user_id"]').val(userIdFromUrl);
            }

            // Ajax: Get user ID by username
            $('#username_input').on('change blur', function () {
                const username = $(this).val();
                if (username.length > 2) {
                    $.ajax({
                        url: '<?= base_url("admin/get_user_id_by_username") ?>',
                        type: 'GET',
                        data: { username: username },
                        success: function (response) {
                            const res = JSON.parse(response);
                            if (res.status === 'success') {
                                $('#user_id_input').val(res.user_id);
                            } else {
                                Swal.fire('User not found', 'Please check the username.', 'warning');
                                $('#user_id_input').val('');
                            }
                        },
                        error: function () {
                            Swal.fire('Error', 'Could not fetch user ID.', 'error');
                        }
                    });
                }
            });

            // Toggle hold_note
            $('#project_status').change(function () {
                if ($(this).val() === 'hold') {
                    $('#hold_note').removeClass('d-none').attr('required', true);
                } else {
                    $('#hold_note').addClass('d-none').removeAttr('required');
                }
            });

            // Toggle custom payment method
            $('#mode_of_payment').change(function () {
                if ($(this).val() === 'others') {
                    $('#custom_payment_method').removeClass('d-none').attr('required', true);
                } else {
                    $('#custom_payment_method').addClass('d-none').removeAttr('required');
                }
            });

            // Generate Payment Schedule
            $('#generate_payment_schedule').click(function () {
                const projectPrice = parseFloat($('#project_price').val()) || 0;
                const periodType = $('#period_type').val();
                const numIntervals = parseInt($('#number_of_intervals').val()) || 0;
                const startDateStr = $('input[name="project_start_date"]').val();

                // Basic validation
                if (!projectPrice || !numIntervals || !startDateStr) {
                    Swal.fire('Invalid Input', 'Enter Project Price, Start Date, and Number of Intervals.', 'warning');
                    return;
                }

                // Each installment amount
                const installmentAmount = (projectPrice / numIntervals);

                // Clear existing entries
                $('#payment-period-container').empty();

                // We'll use plain JS date manipulation:
                let currentDate = new Date(startDateStr);

                for (let i = 0; i < numIntervals; i++) {
                    // Payment date is currentDate as yyyy-mm-dd
                    let paymentDate = formatDate(currentDate);

                    // For the last_payment_date, we clone and increment
                    let lastPaymentDateObj = new Date(currentDate);
                    if (periodType === 'weeks') {
                        lastPaymentDateObj.setDate(lastPaymentDateObj.getDate() + 7);
                    } else if (periodType === 'months') {
                        // Move to next month
                        lastPaymentDateObj.setMonth(lastPaymentDateObj.getMonth() + 1);
                    } else if (periodType === 'days') {
                        lastPaymentDateObj.setDate(lastPaymentDateObj.getDate() + 1);
                    }

                    let lastPaymentDateStr = formatDate(lastPaymentDateObj);

                    // Prepare the next iteration start date
                    currentDate = new Date(lastPaymentDateObj);

                    // Build the row
                    let paymentRow = `
                        <div class="input-group mb-2 payment-entry">
                            <label class="form-control-plaintext payment-label">
                                ${i + 1} (${periodType}) Payment
                            </label>

                            <!-- Payment Date -->
                            <input type="date" class="form-control"
                                   name="payment_dates[]"
                                   value="${paymentDate}" required>

                            <!-- Last Payment Date -->
                            <input type="date" class="form-control"
                                   name="last_payment_dates[]"
                                   value="${lastPaymentDateStr}" required>

                            <!-- Amount for this installment -->
                            <input type="number" step="0.01" class="form-control"
                                   name="payment_amounts[]"
                                   value="${installmentAmount.toFixed(2)}"
                                   placeholder="Amount" required>

                            <select class="form-control payment-status" name="payment_status[]" required>
                                <option value="pending" selected>Pending</option>
                                <option value="success">Success</option>
                                <option value="hold">Hold</option>
                            </select>
                            <textarea class="form-control mt-2 d-none hold-note"
                                      name="hold_notes[]"
                                      placeholder="Enter reason for hold"></textarea>

                            <div class="input-group-append">
                                <button type="button" class="btn btn-danger remove-entry">
                                    <i class="fas fa-trash"></i>
                                </button>
                            </div>
                        </div>
                    `;
                    $('#payment-period-container').append(paymentRow);
                }
            });

            // Remove a payment entry
            $(document).on('click', '.remove-entry', function () {
                $(this).closest('.payment-entry').remove();
            });

            // Toggle hold note
            $(document).on('change', '.payment-status', function () {
                if ($(this).val() === 'hold') {
                    $(this).siblings('.hold-note').removeClass('d-none').attr('required', true);
                } else {
                    $(this).siblings('.hold-note').addClass('d-none').removeAttr('required');
                }
            });

            // Handle the form submission
            $('#projectForm').on('submit', function (e) {
                e.preventDefault();

                Swal.fire({
                    title: 'Saving...',
                    text: 'Please wait while we save the project details.',
                    allowOutsideClick: false,
                    didOpen: () => {
                        Swal.showLoading();
                    }
                });

                $.ajax({
                    url: '<?= site_url("admin/save_project_order") ?>',
                    type: 'POST',
                    data: new FormData(this),
                    processData: false,
                    contentType: false,
                    success: function (response) {
                        Swal.close();
                        try {
                            let res = JSON.parse(response);
                            if (res.status === 'success') {
                                Swal.fire({
                                    icon: 'success',
                                    title: 'Project Saved',
                                    text: res.message || 'Project details were saved successfully!'
                                }).then(() => {
                                    location.reload();
                                });
                            } else {
                                Swal.fire({
                                    icon: 'error',
                                    title: 'Error',
                                    text: res.message || 'There was a problem saving the project details.'
                                });
                            }
                        } catch (err) {
                            console.error(err);
                            Swal.fire({
                                icon: 'error',
                                title: 'Error',
                                text: 'Unexpected response.'
                            });
                        }
                    },
                    error: function () {
                        Swal.close();
                        Swal.fire({
                            icon: 'error',
                            title: 'Error',
                            text: 'There was a problem saving the project details. Please try again.'
                        });
                    }
                });
            });

            // Delete project
            $(document).on('click', '.delete-project', function () {
                const projectId = $(this).data('id');
                Swal.fire({
                    title: 'Are you sure?',
                    text: 'This will delete the project and associated files!',
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, delete it!',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        $.ajax({
                            url: '<?= site_url("admin/delete_project_order") ?>/' + projectId,
                            type: 'POST',
                            success: function (response) {
                                const result = JSON.parse(response);
                                if (result.status === 'success') {
                                    Swal.fire('Deleted!', 'The project has been deleted.', 'success')
                                        .then(() => { location.reload(); });
                                } else {
                                    Swal.fire('Error!', 'An error occurred while deleting the project.', 'error');
                                }
                            },
                            error: function () {
                                Swal.fire('Error!', 'An error occurred while deleting the project.', 'error');
                            }
                        });
                    }
                });
            });

            // Edit project fetch
            $('.edit-project').on('click', function () {
                var projectId = $(this).data('id');
                $.ajax({
                    url: '<?= base_url("admin/get_project_with_payments/"); ?>' + projectId,
                    method: 'GET',
                    dataType: 'json',
                    success: function (response) {
                        const data = response.project;
                        const paymentPeriods = response.payment_periods;

                        $('#editProjectId').val(data.id);
                        $('#editProjectName').val(data.project_name);
                        $('#editProjectPurpose').val(data.project_purpose);
                        $('#editProjectStatus').val(data.project_status);
                        $('#editHoldNote').val(data.hold_note);
                        $('#editProjectStartDate').val(data.project_start_date);
                        $('#editProjectEndDate').val(data.project_end_date);
                        $('#editProjectPrice').val(data.project_price);
                        $('#editProjectPrice_display').val(formatIndianRupee(data.project_price));
                        $('#editModeOfPayment').val(data.mode_of_payment);
                        $('#editCustomPaymentMethod').val(data.custom_payment_method);
                        $('#editPaymentStructure').val(data.payment_structure);
                        $('#editGstApplicable').prop('checked', parseInt(data.gst_applicable, 10) !== 0);

                        // Load payment periods
                        loadPaymentPeriods(paymentPeriods, data.user_id);

                        // Store user_id for payment period operations
                        window.currentEditingUserId = data.user_id;

                        // Initial balance calculation
                        updateBalanceCalculation(paymentPeriods);

                        $('#editProjectModal').modal('show');
                    }
                });
            });

        });

        // Helper: format date to YYYY-MM-DD
        function formatDate(dateObj) {
            let year = dateObj.getFullYear();
            let month = (dateObj.getMonth() + 1).toString().padStart(2, '0');
            let day = dateObj.getDate().toString().padStart(2, '0');
            return `${year}-${month}-${day}`;
        }

        // ================= PAYMENT PERIODS MANAGEMENT =================

        function loadPaymentPeriods(paymentPeriods, userId) {
            const container = $('#paymentPeriodsContainer');
            container.empty();

            if (paymentPeriods.length === 0) {
                container.html(`
                    <div class="empty-state">
                        <i class="fas fa-money-bill-wave"></i>
                        <h6>No Payment Periods</h6>
                        <p class="mb-0">Click "Add Payment" to create your first payment period.</p>
                    </div>
                `);
            } else {
                paymentPeriods.forEach(function(period, index) {
                    const periodHtml = createPaymentPeriodHtml(period, index, userId);
                    container.append(periodHtml);
                });
            }

            // Update balance calculation
            updateBalanceCalculation(paymentPeriods);
        }

        function createPaymentPeriodHtml(period, index, userId) {
            const statusOptions = [
                { value: 'pending', label: 'Pending', class: 'badge-warning', borderClass: 'border-left-warning' },
                { value: 'success', label: 'Success', class: 'badge-success', borderClass: 'border-left-success' },
                { value: 'hold', label: 'Hold', class: 'badge-danger', borderClass: 'border-left-danger' }
            ];

            let statusBadge = '';
            let statusSelect = '';
            let borderClass = 'border-left-primary';

            statusOptions.forEach(function(option) {
                const selected = period.payment_status === option.value ? 'selected' : '';
                statusSelect += `<option value="${option.value}" ${selected}>${option.label}</option>`;

                if (period.payment_status === option.value) {
                    statusBadge = `<span class="badge ${option.class}">${option.label}</span>`;
                    borderClass = option.borderClass;
                }
            });

            return `
                <div class="card mb-3 payment-period-card ${borderClass}" data-period-id="${period.id}">
                    <div class="card-header py-2 d-flex justify-content-between align-items-center">
                        <div>
                            <strong class="text-primary">${period.label || 'Payment #' + (index + 1)}</strong>
                            <div class="mt-1">${statusBadge}</div>
                        </div>
                        <div class="btn-group" role="group">
                            <button type="button" class="btn btn-sm btn-outline-primary edit-payment-period" data-period-id="${period.id}" title="Edit Payment">
                                <i class="fas fa-edit"></i>
                            </button>
                            <button type="button" class="btn btn-sm btn-outline-danger delete-payment-period" data-period-id="${period.id}" title="Delete Payment">
                                <i class="fas fa-trash"></i>
                            </button>
                        </div>
                    </div>
                    <div class="card-body py-2">
                        <div class="row">
                            <div class="col-12 mb-2">
                                <div class="d-flex justify-content-between">
                                    <span class="text-muted">Total Amount:</span>
                                    <strong class="text-success">₹${formatIndianRupee(period.amount)}</strong>
                                </div>
                                <div class="mt-1">
                                    <small class="text-muted">
                                        <i class="fas fa-receipt"></i>
                                        Base: ₹${formatIndianRupee(period.base_amount || (period.amount / 1.18))} +
                                        GST (${period.gst_rate || 18}%): ₹${formatIndianRupee(period.gst_amount || (period.amount - (period.amount / 1.18)))}
                                    </small>
                                </div>
                            </div>
                            <div class="col-12 mb-2">
                                <div class="d-flex justify-content-between">
                                    <span class="text-muted">Payment Date:</span>
                                    <span>${period.payment_date}</span>
                                </div>
                            </div>
                            <div class="col-12 mb-2">
                                <div class="d-flex justify-content-between">
                                    <span class="text-muted">Last Payment:</span>
                                    <span>${period.last_payment_date || 'Not paid'}</span>
                                </div>
                            </div>
                            <div class="col-12 mb-2">
                                <label class="text-muted mb-1">Status:</label>
                                <select class="form-control form-control-sm payment-status-select" data-period-id="${period.id}">
                                    ${statusSelect}
                                </select>
                            </div>
                        </div>
                        ${period.hold_note ? `<div class="mt-2 p-2 bg-light rounded"><small><strong>Hold Note:</strong> ${period.hold_note}</small></div>` : ''}
                    </div>
                </div>
            `;
        }

        // Add new payment period
        $('#addPaymentPeriod').on('click', function() {
            const projectId = $('#editProjectId').val();
            const userId = getCurrentUserId();

            // Set hidden field values
            $('#newPaymentProjectId').val(projectId);
            $('#newPaymentUserId').val(userId);

            // Clear form
            $('#addPaymentPeriodForm')[0].reset();
            $('#newPaymentProjectId').val(projectId);
            $('#newPaymentUserId').val(userId);

            // Show modal
            $('#addPaymentPeriodModal').modal('show');
        });

        // Handle add payment period form submission
        $(document).on('submit', '#addPaymentPeriodForm', function(e) {
            e.preventDefault();
            e.stopPropagation();

            console.log('Form submitted'); // Debug log

            const formData = {
                project_order_id: $('#newPaymentProjectId').val(),
                user_id: $('#newPaymentUserId').val(),
                label: $('#newPaymentLabel').val(),
                amount: $('#newPaymentAmount').val(),
                payment_date: $('#newPaymentDate').val(),
                payment_status: $('#newPaymentStatus').val(),
                currency: $('#newPaymentCurrency').val(),
                last_payment_date: $('#newPaymentLastDate').val(),
                hold_note: $('#newPaymentHoldNote').val(),
                gst_included: $('#newPaymentGstIncluded').is(':checked') ? 'yes' : 'no'
            };

            console.log('Form data:', formData); // Debug log

            // Validate required fields
            if (!formData.label || !formData.amount || !formData.payment_date) {
                Swal.fire('Error!', 'Please fill in all required fields', 'error');
                return false;
            }

            // Show loading state
            const submitBtn = $('#addPaymentPeriodForm button[type="submit"]');
            const originalText = submitBtn.html();
            submitBtn.html('<i class="fas fa-spinner fa-spin"></i> Adding...').prop('disabled', true);

            $.ajax({
                url: '<?= base_url("admin/add_payment_period"); ?>',
                type: 'POST',
                data: formData,
                dataType: 'json',
                beforeSend: function() {
                    console.log('AJAX request starting'); // Debug log
                },
                success: function(response) {
                    console.log('AJAX response:', response); // Debug log
                    if (response.status === 'success') {
                        $('#addPaymentPeriodModal').modal('hide');
                        Swal.fire('Success!', response.message, 'success');
                        // Reload payment periods
                        reloadPaymentPeriods(formData.project_order_id);
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function(xhr, status, error) {
                    console.log('AJAX error:', xhr, status, error); // Debug log
                    Swal.fire('Error!', 'Failed to add payment period: ' + error, 'error');
                },
                complete: function() {
                    // Reset button state
                    submitBtn.html(originalText).prop('disabled', false);
                }
            });

            return false; // Prevent any default form submission
        });

        // Handle edit payment submit button click
        $(document).on('click', '#editPaymentSubmitBtn', function(e) {
            e.preventDefault();
            console.log('Edit submit button clicked'); // Debug log

            const formData = {
                period_id: $('#editPaymentPeriodId').val(),
                label: $('#editPaymentLabel').val(),
                amount: $('#editPaymentAmount').val(),
                payment_date: $('#editPaymentDate').val(),
                payment_status: $('#editPaymentStatus').val(),
                currency: $('#editPaymentCurrency').val(),
                last_payment_date: $('#editPaymentLastDate').val(),
                hold_note: $('#editPaymentHoldNote').val(),
                gst_included: $('#editPaymentGstIncluded').is(':checked') ? 'yes' : 'no'
            };

            console.log('Edit form data:', formData); // Debug log

            // Validate required fields
            if (!formData.label || !formData.amount || !formData.payment_date) {
                Swal.fire('Error!', 'Please fill in all required fields', 'error');
                return false;
            }

            // Show loading state
            const submitBtn = $(this);
            const originalText = submitBtn.html();

            // Check balance validation for edit
            const projectTotal = parseFloat($('#editProjectPrice').val() || '0');
            const currentPaymentsTotal = parseFloat($('#paymentsTotalAmount').text().replace(/[₹,]/g, '') || '0');

            // Get the original amount of the period being edited
            const periodId = formData.period_id;
            let originalAmount = 0;

            // Find the original amount from the current payment periods
            $.ajax({
                url: '<?= base_url("admin/get_project_with_payments/"); ?>' + $('#editProjectId').val(),
                method: 'GET',
                dataType: 'json',
                async: false, // Make synchronous for validation
                success: function(response) {
                    const period = response.payment_periods.find(p => p.id == periodId);
                    if (period) {
                        originalAmount = parseFloat(period.amount) || 0;
                    }
                }
            });

            const newAmount = parseFloat(formData.amount);
            const adjustedTotal = currentPaymentsTotal - originalAmount + newAmount;

            if (adjustedTotal > projectTotal) {
                const overAmount = adjustedTotal - projectTotal;
                Swal.fire({
                    title: 'Balance Warning!',
                    html: `Updating this payment will exceed the project total by <strong>₹${formatIndianRupee(overAmount)}</strong>.<br><br>
                           Project Total: ₹${formatIndianRupee(projectTotal)}<br>
                           Current Payments: ₹${formatIndianRupee(currentPaymentsTotal)}<br>
                           Original Amount: ₹${formatIndianRupee(originalAmount)}<br>
                           New Amount: ₹${formatIndianRupee(newAmount)}<br>
                           <strong>New Total: ₹${formatIndianRupee(adjustedTotal)}</strong><br><br>
                           Do you want to continue?`,
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, Update Anyway',
                    cancelButtonText: 'Cancel',
                    confirmButtonColor: '#f39c12',
                    cancelButtonColor: '#3085d6'
                }).then((result) => {
                    if (result.isConfirmed) {
                        proceedWithEditPayment(formData, submitBtn, originalText);
                    }
                });
                return false;
            }

            proceedWithEditPayment(formData, submitBtn, originalText);
        });

        function proceedWithEditPayment(formData, submitBtn, originalText) {
            submitBtn.html('<i class="fas fa-spinner fa-spin"></i> Updating...').prop('disabled', true);

            $.ajax({
                url: '<?= base_url("admin/update_payment_period"); ?>',
                type: 'POST',
                data: formData,
                dataType: 'json',
                beforeSend: function() {
                    console.log('Edit AJAX request starting'); // Debug log
                },
                success: function(response) {
                    console.log('Edit AJAX response:', response); // Debug log
                    if (response.status === 'success') {
                        $('#editPaymentPeriodModal').modal('hide');
                        Swal.fire('Success!', response.message, 'success');
                        // Reload payment periods
                        const projectId = $('#editProjectId').val();
                        reloadPaymentPeriods(projectId);
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function(xhr, status, error) {
                    console.log('Edit AJAX error:', xhr, status, error); // Debug log
                    Swal.fire('Error!', 'Failed to update payment period: ' + error, 'error');
                },
                complete: function() {
                    // Reset button state
                    submitBtn.html(originalText).prop('disabled', false);
                }
            });
        }

        // Handle add payment submit button click
        $(document).on('click', '#addPaymentSubmitBtn', function(e) {
            e.preventDefault();
            console.log('Submit button clicked'); // Debug log

            const formData = {
                project_order_id: $('#newPaymentProjectId').val(),
                user_id: $('#newPaymentUserId').val(),
                label: $('#newPaymentLabel').val(),
                amount: $('#newPaymentAmount').val(),
                payment_date: $('#newPaymentDate').val(),
                payment_status: $('#newPaymentStatus').val(),
                currency: $('#newPaymentCurrency').val(),
                last_payment_date: $('#newPaymentLastDate').val(),
                hold_note: $('#newPaymentHoldNote').val()
            };

            console.log('Form data:', formData); // Debug log

            // Validate required fields
            if (!formData.label || !formData.amount || !formData.payment_date) {
                Swal.fire('Error!', 'Please fill in all required fields', 'error');
                return false;
            }

            // Show loading state
            const submitBtn = $(this);
            const originalText = submitBtn.html();

            // Check balance validation
            const projectTotal = parseFloat($('#editProjectPrice').val() || '0');
            const currentPaymentsTotal = parseFloat($('#paymentsTotalAmount').text().replace(/[₹,]/g, '') || '0');
            const newAmount = parseFloat(formData.amount);
            const newTotal = currentPaymentsTotal + newAmount;

            if (newTotal > projectTotal) {
                const overAmount = newTotal - projectTotal;
                Swal.fire({
                    title: 'Balance Warning!',
                    html: `Adding this payment will exceed the project total by <strong>₹${formatIndianRupee(overAmount)}</strong>.<br><br>
                           Project Total: ₹${formatIndianRupee(projectTotal)}<br>
                           Current Payments: ₹${formatIndianRupee(currentPaymentsTotal)}<br>
                           New Payment: ₹${formatIndianRupee(newAmount)}<br>
                           <strong>New Total: ₹${formatIndianRupee(newTotal)}</strong><br><br>
                           Do you want to continue?`,
                    icon: 'warning',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, Add Anyway',
                    cancelButtonText: 'Cancel',
                    confirmButtonColor: '#f39c12',
                    cancelButtonColor: '#3085d6'
                }).then((result) => {
                    if (result.isConfirmed) {
                        proceedWithAddPayment(formData, submitBtn, originalText);
                    }
                });
                return false;
            }

            proceedWithAddPayment(formData, submitBtn, originalText);
        });

        function proceedWithAddPayment(formData, submitBtn, originalText) {
            submitBtn.html('<i class="fas fa-spinner fa-spin"></i> Adding...').prop('disabled', true);

            $.ajax({
                url: '<?= base_url("admin/add_payment_period"); ?>',
                type: 'POST',
                data: formData,
                dataType: 'json',
                beforeSend: function() {
                    console.log('AJAX request starting'); // Debug log
                },
                success: function(response) {
                    console.log('AJAX response:', response); // Debug log
                    if (response.status === 'success') {
                        $('#addPaymentPeriodModal').modal('hide');
                        Swal.fire('Success!', response.message, 'success');
                        // Reload payment periods
                        reloadPaymentPeriods(formData.project_order_id);
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function(xhr, status, error) {
                    console.log('AJAX error:', xhr, status, error); // Debug log
                    Swal.fire('Error!', 'Failed to add payment period: ' + error, 'error');
                },
                complete: function() {
                    // Reset button state
                    submitBtn.html(originalText).prop('disabled', false);
                }
            });
        }

        // Handle edit payment period



        function reloadPaymentPeriods(projectId) {
            $.ajax({
                url: '<?= base_url("admin/get_project_with_payments/"); ?>' + projectId,
                method: 'GET',
                dataType: 'json',
                success: function(response) {
                    loadPaymentPeriods(response.payment_periods, response.project.user_id);
                }
            });
        }

        function getCurrentUserId() {
            // Get user_id from the project data - we'll need to store this when loading the modal
            return window.currentEditingUserId || null;
        }

        // ================= BALANCE CALCULATION =================

        function updateBalanceCalculation(paymentPeriods) {
            // Get project total amount
            const projectTotalText = $('#editProjectPrice').val() || '0';
            const projectTotal = parseFloat(projectTotalText.replace(/,/g, '')) || 0;

            // Calculate total of all payment periods
            let paymentsTotal = 0;
            if (paymentPeriods && paymentPeriods.length > 0) {
                paymentsTotal = paymentPeriods.reduce(function(total, period) {
                    return total + (parseFloat(period.amount) || 0);
                }, 0);
            }

            // Calculate balance
            const balance = projectTotal - paymentsTotal;

            // Update display with animation
            $('#projectTotalAmount').text('₹' + formatIndianRupee(projectTotal));
            $('#paymentsTotalAmount').text('₹' + formatIndianRupee(paymentsTotal));

            // Color code the balance
            const balanceElement = $('#balanceAmount');

            // Remove existing classes
            balanceElement.removeClass('text-success text-danger text-warning text-muted pulse');

            if (balance === 0) {
                balanceElement.addClass('text-success'); // Perfect balance
                balanceElement.text('₹' + formatIndianRupee(Math.abs(balance)) + ' ✓');
            } else if (balance > 0) {
                balanceElement.addClass('text-warning'); // Amount remaining
                balanceElement.text('₹' + formatIndianRupee(Math.abs(balance)) + ' Remaining');
            } else {
                balanceElement.addClass('text-danger'); // Over-allocated
                balanceElement.text('₹' + formatIndianRupee(Math.abs(balance)) + ' Over');
            }

            // Add pulse effect for visual feedback
            balanceElement.addClass('pulse');
            setTimeout(() => {
                balanceElement.removeClass('pulse');
            }, 500);

            // Store balance for other functions
            window.currentProjectBalance = balance;
        }

        // Update balance when project price changes
        $('#editProjectPrice_display').on('input', function() {
            // Get current payment periods and recalculate
            const projectId = $('#editProjectId').val();
            if (projectId) {
                $.ajax({
                    url: '<?= base_url("admin/get_project_with_payments/"); ?>' + projectId,
                    method: 'GET',
                    dataType: 'json',
                    success: function(response) {
                        updateBalanceCalculation(response.payment_periods);
                    }
                });
            }
        });

        // Handle payment status change
        $(document).on('change', '.payment-status-select', function() {
            const periodId = $(this).data('period-id');
            const newStatus = $(this).val();

            updatePaymentPeriodStatus(periodId, newStatus);
        });

        function updatePaymentPeriodStatus(periodId, status) {
            $.ajax({
                url: '<?= base_url("admin/update_payment_period"); ?>',
                method: 'POST',
                data: {
                    period_id: periodId,
                    payment_status: status
                },
                dataType: 'json',
                success: function(response) {
                    if (response.status === 'success') {
                        // Update the badge and border
                        const card = $(`.payment-period-card[data-period-id="${periodId}"]`);
                        const badgeClass = status === 'success' ? 'badge-success' :
                                         status === 'hold' ? 'badge-danger' : 'badge-warning';
                        const borderClass = status === 'success' ? 'border-left-success' :
                                          status === 'hold' ? 'border-left-danger' : 'border-left-warning';
                        const badgeText = status.charAt(0).toUpperCase() + status.slice(1);

                        card.find('.badge').removeClass('badge-success badge-warning badge-danger')
                            .addClass(badgeClass).text(badgeText);

                        card.removeClass('border-left-success border-left-warning border-left-danger border-left-primary')
                            .addClass(borderClass);

                        Swal.fire({
                            icon: 'success',
                            title: 'Updated!',
                            text: 'Payment status updated successfully',
                            timer: 2000,
                            showConfirmButton: false
                        });
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function() {
                    Swal.fire('Error!', 'Failed to update payment status', 'error');
                }
            });
        }

        // Handle edit payment period
        $(document).on('click', '.edit-payment-period', function() {
            const periodId = $(this).data('period-id');

            // Get payment period data via AJAX to ensure accuracy
            $.ajax({
                url: '<?= base_url("admin/get_project_with_payments/"); ?>' + $('#editProjectId').val(),
                method: 'GET',
                dataType: 'json',
                success: function(response) {
                    const paymentPeriod = response.payment_periods.find(p => p.id == periodId);
                    if (paymentPeriod) {
                        // Populate edit form
                        $('#editPaymentPeriodId').val(paymentPeriod.id);
                        $('#editPaymentLabel').val(paymentPeriod.label);
                        $('#editPaymentAmount').val(paymentPeriod.amount);
                        $('#editPaymentDate').val(paymentPeriod.payment_date);
                        $('#editPaymentStatus').val(paymentPeriod.payment_status);
                        $('#editPaymentCurrency').val(paymentPeriod.currency || 'INR');
                        $('#editPaymentLastDate').val(paymentPeriod.last_payment_date);
                        $('#editPaymentHoldNote').val(paymentPeriod.hold_note);

                        // Show modal
                        $('#editPaymentPeriodModal').modal('show');
                    }
                },
                error: function() {
                    Swal.fire('Error!', 'Failed to load payment period data', 'error');
                }
            });
        });

        // Handle edit payment period form submission
        $(document).on('submit', '#editPaymentPeriodForm', function(e) {
            e.preventDefault();

            const formData = {
                period_id: $('#editPaymentPeriodId').val(),
                label: $('#editPaymentLabel').val(),
                amount: $('#editPaymentAmount').val(),
                payment_date: $('#editPaymentDate').val(),
                payment_status: $('#editPaymentStatus').val(),
                currency: $('#editPaymentCurrency').val(),
                last_payment_date: $('#editPaymentLastDate').val(),
                hold_note: $('#editPaymentHoldNote').val()
            };

            // Validate required fields
            if (!formData.label || !formData.amount || !formData.payment_date) {
                Swal.fire('Error!', 'Please fill in all required fields', 'error');
                return;
            }

            // Show loading state
            const submitBtn = $('#editPaymentPeriodForm button[type="submit"]');
            const originalText = submitBtn.html();
            submitBtn.html('<i class="fas fa-spinner fa-spin"></i> Updating...').prop('disabled', true);

            $.ajax({
                url: '<?= base_url("admin/update_payment_period"); ?>',
                method: 'POST',
                data: formData,
                dataType: 'json',
                success: function(response) {
                    if (response.status === 'success') {
                        $('#editPaymentPeriodModal').modal('hide');
                        Swal.fire('Success!', response.message, 'success');
                        // Reload payment periods
                        const projectId = $('#editProjectId').val();
                        reloadPaymentPeriods(projectId);
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function() {
                    Swal.fire('Error!', 'Failed to update payment period', 'error');
                },
                complete: function() {
                    // Reset button state
                    submitBtn.html(originalText).prop('disabled', false);
                }
            });
        });



        // Handle delete payment period
        $(document).on('click', '.delete-payment-period', function() {
            const periodId = $(this).data('period-id');

            Swal.fire({
                title: 'Are you sure?',
                text: 'This will permanently delete this payment period. This action cannot be undone.',
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#d33',
                cancelButtonColor: '#3085d6',
                confirmButtonText: 'Yes, delete it!',
                cancelButtonText: 'Cancel'
            }).then((result) => {
                if (result.isConfirmed) {
                    deletePaymentPeriod(periodId);
                }
            });
        });

        function deletePaymentPeriod(periodId) {
            $.ajax({
                url: '<?= base_url("admin/delete_payment_period"); ?>',
                method: 'POST',
                data: {
                    period_id: periodId
                },
                dataType: 'json',
                success: function(response) {
                    if (response.status === 'success') {
                        Swal.fire('Deleted!', response.message, 'success');
                        // Reload payment periods
                        const projectId = $('#editProjectId').val();
                        reloadPaymentPeriods(projectId);
                    } else {
                        Swal.fire('Error!', response.message, 'error');
                    }
                },
                error: function() {
                    Swal.fire('Error!', 'Failed to delete payment period', 'error');
                }
            });
        }
    </script>

    <script>
        $(document).ready(function () {
            // Initialize the DataTable
            moment.updateLocale('en', {
                relativeTime: {
                    future: 'in %s',
                    past: '%s',
                    s: 'a few seconds',
                    ss: '%d sec ago',
                    m: '1 min ago',
                    mm: '%d min ago',
                    h: '1 hour ago',
                    hh: '%d hours ago',
                    d: '1 day ago',
                    dd: '%d days ago',
                    M: '1 month ago',
                    MM: '%d months ago',
                    y: '1 year ago',
                    yy: '%d years ago'
                }
            });
            const messagesTable = $('#messagesTable').DataTable({
                ajax: {
                    url: '<?php echo base_url("Admin/get_messages"); ?>',
                    dataSrc: ''
                },
                columns: [
                    { data: 'id' },
                    { data: 'name' },
                    { data: 'username' },
                    { data: 'message' },
                    { data: 'category' },
                    {
                        data: 'status',
                        render: function (data, type, row) {
                            const statusClass = data === 'read' ? 'text-success' : 'text-danger';
                            const buttonText = data === 'read' ? 'Mark as Unread' : 'Mark as Read';
                            return `
                        <span class="${statusClass}" id="status-${row.id}">${data}</span>
                        <button class="btn btn-sm btn-secondary toggle-status-btn" data-id="${row.id}" data-status="${data}">
                            ${buttonText}
                        </button>
                    `;
                        }
                    },
                    {
                        data: 'created_at',
                        render: function (data, type, row) {
                            if (data) {
                                return moment(data).fromNow();
                            } else {
                                return 'N/A';
                            }
                        }
                    },

                    {
                        data: 'id',
                        render: function (data) {
                            return `
                        <button class="btn btn-danger btn-sm delete-btn" data-id="${data}">
                            <i class="fas fa-trash-alt"></i> Delete
                        </button>`;
                        }
                    }
                ]
            });

            // Handle toggle status button click
            $('#messagesTable').on('click', '.toggle-status-btn', function () {
                const messageId = $(this).data('id');
                const currentStatus = $(this).data('status');
                const newStatus = currentStatus === 'read' ? 'unread' : 'read';

                // If setting to "read," prompt for a reply
                if (newStatus === 'read') {
                    Swal.fire({
                        title: 'Reply to Message',
                        input: 'textarea',
                        inputLabel: 'Your reply:',
                        inputPlaceholder: 'Type your reply here...',
                        showCancelButton: true,
                        confirmButtonText: 'Save Reply & Mark as Read',
                        preConfirm: (reply) => {
                            return new Promise((resolve) => {
                                $.ajax({
                                    url: '<?php echo base_url("Admin/toggle_message_status"); ?>/' + messageId,
                                    type: 'POST',
                                    data: { status: newStatus, reply: reply },
                                    success: function (response) {
                                        const result = JSON.parse(response);
                                        if (result.status === 'success') {
                                            Swal.fire('Updated!', 'The message status and reply have been saved.', 'success');
                                            messagesTable.ajax.reload(); // Reload the DataTable
                                        } else {
                                            Swal.fire('Error!', 'Failed to update the message.', 'error');
                                        }
                                    },
                                    error: function () {
                                        Swal.fire('Error!', 'Server error. Try again later.', 'error');
                                    }
                                });
                            });
                        }
                    });
                } else {
                    // For toggling to unread, no reply is needed
                    $.ajax({
                        url: '<?php echo base_url("Admin/toggle_message_status"); ?>/' + messageId,
                        type: 'POST',
                        data: { status: newStatus },
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Updated!', 'The message status has been updated.', 'success');
                                messagesTable.ajax.reload(); // Reload the DataTable
                            } else {
                                Swal.fire('Error!', 'Failed to update the message status.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error!', 'Server error. Try again later.', 'error');
                        }
                    });
                }
            });
        });


        // Handle delete button click
        $('#messagesTable').on('click', '.delete-btn', function () {
            const messageId = $(this).data('id');

            Swal.fire({
                title: 'Are you sure?',
                text: "This action cannot be undone!",
                icon: 'warning',
                showCancelButton: true,
                confirmButtonColor: '#3085d6',
                cancelButtonColor: '#d33',
                confirmButtonText: 'Yes, delete it!'
            }).then((result) => {
                if (result.isConfirmed) {
                    $.ajax({
                        url: '<?php echo base_url("Admin/delete_message"); ?>/' + messageId,
                        type: 'DELETE',
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Deleted!', 'The message has been deleted.', 'success');
                                messagesTable.ajax.reload(); // Reload the DataTable
                            } else {
                                Swal.fire('Error!', 'Failed to delete the message.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error!', 'Server error. Try again later.', 'error');
                        }
                    });
                }
            });
        });

        // Indian Rupee formatting functions
        function formatIndianRupee(amount) {
            if (!amount || isNaN(amount)) return '';

            // Convert to number and format with Indian comma system
            const num = parseFloat(amount);
            return num.toLocaleString('en-IN');
        }

        function parseIndianRupee(formattedAmount) {
            if (!formattedAmount) return '';

            // Remove all commas and convert to number
            return formattedAmount.replace(/,/g, '');
        }

        // Format project price input (Create form)
        $('#project_price_display').on('input', function() {
            let value = $(this).val().replace(/,/g, ''); // Remove existing commas

            if (value && !isNaN(value)) {
                const formatted = formatIndianRupee(value);
                $(this).val(formatted);
                $('#project_price').val(value); // Store raw number in hidden field
            } else {
                $('#project_price').val('');
            }
        });

        // Format project price input (Edit form)
        $('#editProjectPrice_display').on('input', function() {
            let value = $(this).val().replace(/,/g, ''); // Remove existing commas

            if (value && !isNaN(value)) {
                const formatted = formatIndianRupee(value);
                $(this).val(formatted);
                $('#editProjectPrice').val(value); // Store raw number in hidden field
            } else {
                $('#editProjectPrice').val('');
            }
        });

        // Update the generate payment schedule function to use the hidden field
        $('#generate_payment_schedule').off('click').on('click', function () {
            const projectPrice = parseFloat($('#project_price').val()) || 0; // Use hidden field value
            const periodType = $('#period_type').val();
            const numIntervals = parseInt($('#number_of_intervals').val()) || 0;
            const startDateStr = $('input[name="project_start_date"]').val();

            // Basic validation
            if (!projectPrice || !numIntervals || !startDateStr) {
                Swal.fire('Invalid Input', 'Enter Project Price, Start Date, and Number of Intervals.', 'warning');
                return;
            }

            // Each installment amount
            const installmentAmount = (projectPrice / numIntervals);

            // Continue with existing payment schedule generation logic...
            // (Rest of the function remains the same)
            const startDate = new Date(startDateStr);
            let paymentSchedule = [];

            for (let i = 0; i < numIntervals; i++) {
                let paymentDate = new Date(startDate);
                let lastPaymentDate = new Date(startDate);

                if (periodType === 'weekly') {
                    paymentDate.setDate(startDate.getDate() + (i * 7));
                    lastPaymentDate.setDate(startDate.getDate() + ((i + 1) * 7) - 1);
                } else if (periodType === 'monthly') {
                    paymentDate.setMonth(startDate.getMonth() + i);
                    lastPaymentDate.setMonth(startDate.getMonth() + i + 1);
                    lastPaymentDate.setDate(0);
                }

                paymentSchedule.push({
                    paymentDate: paymentDate.toISOString().split('T')[0],
                    lastPaymentDate: lastPaymentDate.toISOString().split('T')[0],
                    amount: installmentAmount.toFixed(2)
                });
            }

            // Clear existing schedule
            $('#payment_schedule_container').empty();

            // Generate HTML for payment schedule
            paymentSchedule.forEach((payment, index) => {
                const scheduleHtml = `
                    <div class="payment-schedule-item border p-3 mb-3 rounded">
                        <h6>Payment ${index + 1}</h6>
                        <div class="form-row">
                            <div class="form-group col-md-3">
                                <label>Payment Date</label>
                                <input type="date" class="form-control" name="payment_dates[]" value="${payment.paymentDate}" required>
                            </div>
                            <div class="form-group col-md-3">
                                <label>Last Payment Date</label>
                                <input type="date" class="form-control" name="last_payment_dates[]" value="${payment.lastPaymentDate}" required>
                            </div>
                            <div class="form-group col-md-2">
                                <label>Amount (₹)</label>
                                <input type="number" class="form-control" name="payment_amounts[]" value="${payment.amount}" step="0.01" required>
                            </div>
                            <div class="form-group col-md-2">
                                <label>Status</label>
                                <select class="form-control" name="payment_statuses[]" required>
                                    <option value="pending">Pending</option>
                                    <option value="success">Success</option>
                                    <option value="hold">Hold</option>
                                </select>
                            </div>
                            <div class="form-group col-md-2">
                                <label>Hold Note</label>
                                <input type="text" class="form-control" name="hold_notes[]" placeholder="Optional">
                            </div>
                        </div>
                    </div>
                `;
                $('#payment_schedule_container').append(scheduleHtml);
            });

            $('#payment_schedule_section').show();
        });

    </script>

    <!-- Add Payment Period Modal -->
    <div class="modal fade" id="addPaymentPeriodModal" tabindex="-1" role="dialog" aria-labelledby="addPaymentPeriodModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg" role="document">
            <div class="modal-content">
                <div class="modal-header bg-success text-white">
                    <h5 class="modal-title" id="addPaymentPeriodModalLabel">
                        <i class="fas fa-plus-circle"></i> Add New Payment Period
                    </h5>
                    <button type="button" class="close text-white" data-dismiss="modal" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
                <form id="addPaymentPeriodForm" method="post" action="javascript:void(0);">
                    <div class="modal-body">
                        <div class="row">
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="newPaymentLabel" class="font-weight-bold">
                                        <i class="fas fa-tag"></i> Payment Label <span class="text-danger">*</span>
                                    </label>
                                    <input type="text" class="form-control" id="newPaymentLabel" name="label"
                                           placeholder="e.g., 1st Installment, Final Payment" required>
                                    <small class="form-text text-muted">Give this payment period a descriptive name</small>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="newPaymentAmount" class="font-weight-bold">
                                        <i class="fas fa-rupee-sign"></i> Amount (₹) <span class="text-danger">*</span>
                                    </label>
                                    <div class="input-group">
                                        <div class="input-group-prepend">
                                            <span class="input-group-text">₹</span>
                                        </div>
                                        <input type="number" class="form-control" id="newPaymentAmount" name="amount"
                                               step="0.01" min="0" placeholder="0.00" required>
                                    </div>
                                    <div class="form-check mt-2">
                                        <input class="form-check-input" type="checkbox" id="newPaymentGstIncluded" checked>
                                        <label class="form-check-label" for="newPaymentGstIncluded">
                                            <small class="text-success"><i class="fas fa-receipt"></i> Amount includes 18% GST</small>
                                        </label>
                                    </div>
                                    <small class="form-text text-muted">Enter the payment amount (GST will be calculated automatically)</small>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="newPaymentDate" class="font-weight-bold">
                                        <i class="fas fa-calendar-alt"></i> Payment Date <span class="text-danger">*</span>
                                    </label>
                                    <input type="date" class="form-control" id="newPaymentDate" name="payment_date" required>
                                    <small class="form-text text-muted">When is this payment due?</small>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="newPaymentStatus" class="font-weight-bold">
                                        <i class="fas fa-info-circle"></i> Payment Status
                                    </label>
                                    <select class="form-control" id="newPaymentStatus" name="payment_status">
                                        <option value="pending" selected>Pending</option>
                                        <option value="success">Success</option>
                                        <option value="hold">Hold</option>
                                    </select>
                                    <small class="form-text text-muted">Current status of this payment</small>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="newPaymentCurrency" class="font-weight-bold">
                                        <i class="fas fa-coins"></i> Currency
                                    </label>
                                    <select class="form-control" id="newPaymentCurrency" name="currency">
                                        <option value="INR" selected>INR (₹)</option>
                                        <option value="USD">USD ($)</option>
                                        <option value="EUR">EUR (€)</option>
                                    </select>
                                    <small class="form-text text-muted">Payment currency</small>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="newPaymentLastDate" class="font-weight-bold">
                                        <i class="fas fa-calendar-check"></i> Last Payment Date
                                    </label>
                                    <input type="date" class="form-control" id="newPaymentLastDate" name="last_payment_date">
                                    <small class="form-text text-muted">When was this payment actually received? (Optional)</small>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <div class="col-md-12">
                                <div class="form-group">
                                    <label for="newPaymentHoldNote" class="font-weight-bold">
                                        <i class="fas fa-sticky-note"></i> Hold Note / Comments
                                    </label>
                                    <textarea class="form-control" id="newPaymentHoldNote" name="hold_note"
                                              rows="3" placeholder="Add any notes, reasons for hold, or additional comments..."></textarea>
                                    <small class="form-text text-muted">Optional notes about this payment period</small>
                                </div>
                            </div>
                        </div>

                        <!-- Hidden fields -->
                        <input type="hidden" id="newPaymentProjectId" name="project_order_id">
                        <input type="hidden" id="newPaymentUserId" name="user_id">
                    </div>
                    <div class="modal-footer">
                        <button type="button" class="btn btn-secondary" data-dismiss="modal">
                            <i class="fas fa-times"></i> Cancel
                        </button>
                        <button type="button" class="btn btn-success" id="addPaymentSubmitBtn">
                            <i class="fas fa-plus"></i> Add Payment Period
                        </button>
                    </div>
                </form>
            </div>
        </div>
    </div>

    <!-- Edit Payment Period Modal -->
    <div class="modal fade" id="editPaymentPeriodModal" tabindex="-1" role="dialog" aria-labelledby="editPaymentPeriodModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg" role="document">
            <div class="modal-content">
                <div class="modal-header bg-primary text-white">
                    <h5 class="modal-title" id="editPaymentPeriodModalLabel">
                        <i class="fas fa-edit"></i> Edit Payment Period
                    </h5>
                    <button type="button" class="close text-white" data-dismiss="modal" aria-label="Close">
                        <span aria-hidden="true">&times;</span>
                    </button>
                </div>
                <form id="editPaymentPeriodForm" method="post" action="javascript:void(0);">
                    <div class="modal-body">
                        <div class="row">
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="editPaymentLabel" class="font-weight-bold">
                                        <i class="fas fa-tag"></i> Payment Label <span class="text-danger">*</span>
                                    </label>
                                    <input type="text" class="form-control" id="editPaymentLabel" name="label"
                                           placeholder="e.g., 1st Installment, Final Payment" required>
                                    <small class="form-text text-muted">Give this payment period a descriptive name</small>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="editPaymentAmount" class="font-weight-bold">
                                        <i class="fas fa-rupee-sign"></i> Amount (₹) <span class="text-danger">*</span>
                                    </label>
                                    <div class="input-group">
                                        <div class="input-group-prepend">
                                            <span class="input-group-text">₹</span>
                                        </div>
                                        <input type="number" class="form-control" id="editPaymentAmount" name="amount"
                                               step="0.01" min="0" placeholder="0.00" required>
                                    </div>
                                    <div class="form-check mt-2">
                                        <input class="form-check-input" type="checkbox" id="editPaymentGstIncluded" checked>
                                        <label class="form-check-label" for="editPaymentGstIncluded">
                                            <small class="text-success"><i class="fas fa-receipt"></i> Amount includes 18% GST</small>
                                        </label>
                                    </div>
                                    <small class="form-text text-muted">Enter the payment amount (GST will be calculated automatically)</small>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="editPaymentDate" class="font-weight-bold">
                                        <i class="fas fa-calendar-alt"></i> Payment Date <span class="text-danger">*</span>
                                    </label>
                                    <input type="date" class="form-control" id="editPaymentDate" name="payment_date" required>
                                    <small class="form-text text-muted">When is this payment due?</small>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="editPaymentStatus" class="font-weight-bold">
                                        <i class="fas fa-info-circle"></i> Payment Status
                                    </label>
                                    <select class="form-control" id="editPaymentStatus" name="payment_status">
                                        <option value="pending">Pending</option>
                                        <option value="success">Success</option>
                                        <option value="hold">Hold</option>
                                    </select>
                                    <small class="form-text text-muted">Current status of this payment</small>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="editPaymentCurrency" class="font-weight-bold">
                                        <i class="fas fa-coins"></i> Currency
                                    </label>
                                    <select class="form-control" id="editPaymentCurrency" name="currency">
                                        <option value="INR">INR (₹)</option>
                                        <option value="USD">USD ($)</option>
                                        <option value="EUR">EUR (€)</option>
                                    </select>
                                    <small class="form-text text-muted">Payment currency</small>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="form-group">
                                    <label for="editPaymentLastDate" class="font-weight-bold">
                                        <i class="fas fa-calendar-check"></i> Last Payment Date
                                    </label>
                                    <input type="date" class="form-control" id="editPaymentLastDate" name="last_payment_date">
                                    <small class="form-text text-muted">When was this payment actually received? (Optional)</small>
                                </div>
                            </div>
                        </div>

                        <div class="row">
                            <div class="col-md-12">
                                <div class="form-group">
                                    <label for="editPaymentHoldNote" class="font-weight-bold">
                                        <i class="fas fa-sticky-note"></i> Hold Note / Comments
                                    </label>
                                    <textarea class="form-control" id="editPaymentHoldNote" name="hold_note"
                                              rows="3" placeholder="Add any notes, reasons for hold, or additional comments..."></textarea>
                                    <small class="form-text text-muted">Optional notes about this payment period</small>
                                </div>
                            </div>
                        </div>

                        <!-- Hidden field for period ID -->
                        <input type="hidden" id="editPaymentPeriodId" name="period_id">
                    </div>
                    <div class="modal-footer">
                        <button type="button" class="btn btn-secondary" data-dismiss="modal">
                            <i class="fas fa-times"></i> Cancel
                        </button>
                        <button type="button" class="btn btn-primary" id="editPaymentSubmitBtn">
                            <i class="fas fa-save"></i> Update Payment Period
                        </button>
                    </div>
                </form>
            </div>
        </div>
    </div>

    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

</body>

</html>