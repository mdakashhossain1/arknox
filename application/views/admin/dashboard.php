<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <title><?php echo $title; ?></title>
    <?php $this->load->view('admin/adminheadertop') ?>
    <!-- Custom fonts and styles for the admin dashboard -->
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet"
        type="text/css">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>
            </div>

            <!-- Begin Page Content -->
            <div class="container-fluid">

                <!-- Page Heading -->
                <div class="d-sm-flex align-items-center justify-content-between mb-4">
                    <h1 class="h3 mb-0 text-gray-800">Dashboard</h1>
                    <a href="#" class="d-none d-sm-inline-block btn btn-sm btn-primary shadow-sm"><i
                            class="fas fa-download fa-sm text-white-50"></i> Generate Report</a>
                </div>

                <?php if (!empty($cron_warning)): ?>
                    <div class="alert alert-warning alert-dismissible fade show" role="alert">
                        <h4 class="alert-heading"><i class="fas fa-exclamation-triangle"></i> Automated Tasks Not Running
                            Recently</h4>
                        <p>It appears that the automated tasks (cron jobs) have not run in the last 24 hours. These tasks
                            are essential for sending birthday wishes and payment reminders to users.</p>
                        <hr>
                        <p class="mb-0">Please check your cron job configuration in your hosting control panel:</p>
                        <div class="bg-light p-2 rounded my-2">
                            <code>curl -s "<?php echo base_url('cron/master_cron'); ?>?token=8c6c7cf9698390d2f9e9b0189ff3434d" > /dev/null</code>
                        </div>
                        <p>This should be set to run daily. <a href="<?php echo base_url('crontest'); ?>"
                                class="alert-link">Visit the Cron Job Testing Area</a> to manually run the tasks or check
                            their status.</p>
                        <button type="button" class="close" data-dismiss="alert" aria-label="Close">
                            <span aria-hidden="true">&times;</span>
                        </button>
                    </div>


                <?php endif; ?>

                <!-- Content Row -->
                <div class="row">

                    <!-- user count -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-primary shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-primary text-uppercase mb-1">
                                            Users</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800"><?php echo $total_users; ?>
                                        </div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-users fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Total Revenue Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-success shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                                            Total Revenue</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            ₹<?php echo number_format($total_revenue, 2); ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-dollar-sign fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Pending Payments Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-warning shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                                            Pending Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $total_pending_count; ?></div>
                                        <div class="small text-muted mt-1">
                                            ₹<?php echo number_format($total_pending_amount, 2); ?> pending</div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-clock fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Earnings (Monthly) Card Example -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-info shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-info text-uppercase mb-1">Tasks
                                        </div>
                                        <div class="row no-gutters align-items-center">
                                            <div class="col-auto">
                                                <div class="h5 mb-0 mr-3 font-weight-bold text-gray-800">50%</div>
                                            </div>
                                            <div class="col">
                                                <div class="progress progress-sm mr-2">
                                                    <div class="progress-bar bg-info" role="progressbar"
                                                        style="width: 50%" aria-valuenow="50" aria-valuemin="0"
                                                        aria-valuemax="100"></div>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-clipboard-list fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>


                </div>

                <!-- Projects Status Row -->
                <div class="row">
                    <!-- Active Projects Card -->
                    <div class="col-xl-4 col-md-6 mb-4">
                        <div class="card border-left-primary shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-primary text-uppercase mb-1">
                                            Active Projects</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $active_projects_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-project-diagram fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Completed Projects Card -->
                    <div class="col-xl-4 col-md-6 mb-4">
                        <div class="card border-left-success shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                                            Completed Projects</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $completed_projects_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-check-circle fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- On-Hold Projects Card -->
                    <div class="col-xl-4 col-md-6 mb-4">
                        <div class="card border-left-warning shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                                            On-Hold Projects</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $hold_projects_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-pause-circle fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Manual Payments Row -->
                <div class="row">
                    <div class="col-12 mb-2">
                        <h6 class="font-weight-bold text-primary">Manual Payments</h6>
                    </div>

                    <!-- Total Manual Payments Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-info shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-info text-uppercase mb-1">
                                            Total Manual Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $offline_pending_count + $offline_success_count + $offline_rejected_count; ?>
                                        </div>
                                        <div class="small text-muted mt-1">
                                            ₹<?php echo number_format($offline_pending_amount + $offline_success_amount + $offline_rejected_amount, 2); ?>
                                        </div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-money-bill-alt fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Pending Manual Payments Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-warning shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                                            Pending Manual Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $offline_pending_count; ?></div>
                                        <div class="small text-muted mt-1">
                                            ₹<?php echo number_format($offline_pending_amount, 2); ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-clock fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Successful Manual Payments Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-success shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                                            Successful Manual Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $offline_success_count; ?></div>
                                        <div class="small text-muted mt-1">
                                            ₹<?php echo number_format($offline_success_amount, 2); ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-check fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Rejected Manual Payments Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-danger shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-danger text-uppercase mb-1">
                                            Rejected Manual Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $offline_rejected_count; ?></div>
                                        <div class="small text-muted mt-1">
                                            ₹<?php echo number_format($offline_rejected_amount, 2); ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-times-circle fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Razorpay Payments Row -->
                <div class="row">
                    <div class="col-12 mb-2">
                        <h6 class="font-weight-bold text-primary">Razorpay Payments</h6>
                    </div>

                    <!-- Total Razorpay Payments Card -->
                    <div class="col-xl-4 col-md-6 mb-4">
                        <div class="card border-left-info shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-info text-uppercase mb-1">
                                            Total Razorpay Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $total_online_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-credit-card fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Successful Razorpay Payments Card -->
                    <div class="col-xl-4 col-md-6 mb-4">
                        <div class="card border-left-success shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                                            Successful Razorpay Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $online_success_count; ?></div>
                                        <div class="small text-muted mt-1">
                                            ₹<?php echo number_format($online_success_amount, 2); ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-check fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Failed Razorpay Payments Card -->
                    <div class="col-xl-4 col-md-6 mb-4">
                        <div class="card border-left-danger shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-danger text-uppercase mb-1">
                                            Failed Razorpay Payments</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $online_failed_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-times-circle fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Website Content Row -->
                <div class="row">
                    <div class="col-12 mb-2">
                        <h6 class="font-weight-bold text-primary">Website Content</h6>
                    </div>

                    <!-- Home Banners Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-primary shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-primary text-uppercase mb-1">
                                            Home Banners</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $home_banners_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-images fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- FAQs Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-info shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-info text-uppercase mb-1">
                                            FAQs</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800"><?php echo $faqs_count; ?>
                                        </div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-question-circle fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Testimonials Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-success shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                                            Testimonials</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $testimonials_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-quote-right fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Portfolio Projects Card -->
                    <div class="col-xl-3 col-md-6 mb-4">
                        <div class="card border-left-warning shadow h-100 py-2">
                            <div class="card-body">
                                <div class="row no-gutters align-items-center">
                                    <div class="col mr-2">
                                        <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                                            Portfolio Projects</div>
                                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                                            <?php echo $portfolio_projects_count; ?></div>
                                    </div>
                                    <div class="col-auto">
                                        <i class="fas fa-briefcase fa-2x text-gray-300"></i>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Content Row -->

                <div class="row">

                    <!-- Revenue Chart -->
                    <div class="col-xl-8 col-lg-7">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Monthly Revenue Overview
                                    (<?php echo date('Y'); ?>)</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshRevenueChart">Refresh Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/payment_completed'); ?>">View All
                                            Payments</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-area">
                                    <canvas id="revenueChart"
                                        data-revenue='<?php echo json_encode($revenue_by_month); ?>'></canvas>
                                </div>
                                <div class="mt-4 text-center small" id="topRevenueMonths">
                                    <!-- Top revenue months will be populated by JavaScript -->
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Payment Status Pie Chart -->
                    <div class="col-xl-4 col-lg-5">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Payment Status</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshPaymentStatusChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/payment_completed'); ?>">View Completed
                                            Payments</a>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/payment_pending'); ?>">View Pending
                                            Payments</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <!-- Debug info -->
                                <div class="small text-muted mb-2">
                                    Debug: Success Count: <?php echo $total_success_count; ?>,
                                    Pending Count: <?php echo $total_pending_count; ?>
                                </div>
                                <div class="chart-pie pt-4 pb-2" style="height: 300px;">
                                    <canvas id="paymentStatusPieChart"
                                        data-success-count="<?php echo $total_success_count; ?>"
                                        data-pending-count="<?php echo $total_pending_count; ?>"></canvas>
                                </div>
                                <div class="mt-4 text-center small">
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-success"></i> Success
                                        (<?php echo $total_success_count; ?>)
                                    </span>
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-warning"></i> Pending
                                        (<?php echo $total_pending_count; ?>)
                                    </span>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the distribution of successful vs
                                        pending payments in the payment_periods table.</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Payment Charts Row -->
                <div class="row">
                    <!-- Online vs Offline Payments Chart -->
                    <div class="col-xl-4 col-lg-5">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Online vs Offline Payments</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshPaymentComparisonChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/payment_completed'); ?>">View All
                                            Payments</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-pie pt-4 pb-2" style="height: 300px;">
                                    <canvas id="paymentComparisonPieChart"
                                        data-online-count="<?php echo $total_online_count; ?>"
                                        data-offline-count="<?php echo $total_offline_count; ?>"></canvas>
                                </div>
                                <div class="mt-4 text-center small">
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-primary"></i> Online Payments
                                        (<?php echo $total_online_count; ?>)
                                    </span>
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-success"></i> Offline Payments
                                        (<?php echo $total_offline_count; ?>)
                                    </span>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the total number of online vs offline
                                        payment records in the database.</p>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Project Status Distribution Chart -->
                    <div class="col-xl-4 col-lg-5">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Project Status Distribution</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshProjectStatusChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/active_projects'); ?>">View Active
                                            Projects</a>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/competed_projects'); ?>">View Completed
                                            Projects</a>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/hold_projects'); ?>">View On-Hold
                                            Projects</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-pie pt-4 pb-2" style="height: 300px;">
                                    <canvas id="projectStatusPieChart"
                                        data-active-count="<?php echo $project_status_distribution['active']; ?>"
                                        data-completed-count="<?php echo $project_status_distribution['success']; ?>"
                                        data-hold-count="<?php echo $project_status_distribution['hold']; ?>"></canvas>
                                </div>
                                <div class="mt-4 text-center small">
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-primary"></i> Active
                                        (<?php echo $project_status_distribution['active']; ?>)
                                    </span>
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-success"></i> Completed
                                        (<?php echo $project_status_distribution['success']; ?>)
                                    </span>
                                    <span class="mr-2">
                                        <i class="fas fa-circle text-warning"></i> On-Hold
                                        (<?php echo $project_status_distribution['hold']; ?>)
                                    </span>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the distribution of projects by their
                                        current status.</p>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- User Registration Chart -->
                    <div class="col-xl-4 col-lg-5">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">User Registrations by Month</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshRegistrationChart">Refresh Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item" href="<?php echo base_url('admin/users'); ?>">View All
                                            Users</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-bar" style="height: 300px;">
                                    <canvas id="userRegistrationChart"
                                        data-registrations='<?php echo json_encode($user_registrations_by_month); ?>'></canvas>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the number of new user registrations
                                        per month for the current year.</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Additional Charts Row 1 -->
                <div class="row">
                    <!-- Revenue vs Registrations Chart -->
                    <div class="col-xl-8 col-lg-7">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Monthly Revenue vs User Registrations
                                    (<?php echo date('Y'); ?>)</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshRevenueRegistrationsChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/payment_completed'); ?>">View All
                                            Payments</a>
                                        <a class="dropdown-item" href="<?php echo base_url('admin/users'); ?>">View All
                                            Users</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-area" style="height: 300px;">
                                    <canvas id="revenueRegistrationsChart"
                                        data-chart-data='<?php echo json_encode($monthly_revenue_and_registrations); ?>'></canvas>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart compares monthly revenue (left axis) with
                                        user registrations (right axis) for the current year.</p>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Website Content Distribution Chart -->
                    <div class="col-xl-4 col-lg-5">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Website Content Distribution</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshWebsiteContentChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/home_banners'); ?>">Manage Home Banners</a>
                                        <a class="dropdown-item" href="<?php echo base_url('admin/faqs'); ?>">Manage
                                            FAQs</a>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/testimonials'); ?>">Manage Testimonials</a>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/portfolio'); ?>">Manage Portfolio</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-bar" style="height: 300px;">
                                    <canvas id="websiteContentBarChart"
                                        data-content='<?php echo json_encode($website_content_distribution); ?>'></canvas>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the distribution of different types of
                                        content on the website.</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Additional Charts Row 2 -->
                <div class="row">
                    <!-- Message Activity Chart -->
                    <div class="col-xl-8 col-lg-7">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Message Activity by Month
                                    (<?php echo date('Y'); ?>)</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshMessageActivityChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/see_all_new_messages'); ?>">View All
                                            Messages</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-area" style="height: 300px;">
                                    <canvas id="messageActivityChart"
                                        data-message-activity='<?php echo json_encode($message_activity); ?>'></canvas>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the number of messages received each
                                        month for the current year.</p>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- User Registration Distribution Chart -->
                    <div class="col-xl-4 col-lg-5">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">User Registration Distribution</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshUserRegistrationPieChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item" href="<?php echo base_url('admin/users'); ?>">View All
                                            Users</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-pie" style="height: 300px;">
                                    <canvas id="userRegistrationPieChart"
                                        data-registration-distribution='<?php echo json_encode($user_registration_distribution); ?>'></canvas>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the distribution of user registrations
                                        by month for the current year.</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Additional Charts Row 3 -->
                <div class="row">
                    <!-- Payment Method Distribution Chart -->
                    <div class="col-xl-12 col-lg-12">
                        <div class="card shadow mb-4">
                            <!-- Card Header - Dropdown -->
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Payment Method Distribution</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="dropdownMenuLink">
                                        <div class="dropdown-header">Chart Options:</div>
                                        <a class="dropdown-item" href="#" id="refreshPaymentMethodChart">Refresh
                                            Data</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item"
                                            href="<?php echo base_url('admin/active_projects'); ?>">View All
                                            Projects</a>
                                    </div>
                                </div>
                            </div>
                            <!-- Card Body -->
                            <div class="card-body">
                                <div class="chart-bar" style="height: 300px;">
                                    <canvas id="paymentMethodBarChart"
                                        data-payment-methods='<?php echo json_encode($payment_method_distribution); ?>'></canvas>
                                </div>
                                <div class="mt-2 text-center">
                                    <p class="text-muted small">This chart shows the distribution of payment methods
                                        used across all projects.</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Content Row -->
                <div class="row">

                    <!-- Content Column -->
                    <div class="col-lg-6 mb-4">

                        <!-- Project Payment Progress Card -->
                        <div class="card shadow mb-4">
                            <div class="card-header py-3">
                                <h6 class="m-0 font-weight-bold text-primary">Project Payment Progress</h6>
                            </div>
                            <div class="card-body">
                                <?php if (!empty($project_payment_progress)): ?>
                                    <?php foreach ($project_payment_progress as $project): ?>
                                        <h4 class="small font-weight-bold">
                                            <?php echo $project['project_name']; ?>
                                            <span class="float-right">
                                                <?php echo ($project['all_payments_success']) ? 'Complete!' : $project['percentage'] . '%'; ?>
                                            </span>
                                        </h4>
                                        <div class="progress mb-4">
                                            <?php
                                            // Determine progress bar color based on percentage
                                            $barClass = 'bg-danger';
                                            if ($project['percentage'] >= 100 || $project['all_payments_success']) {
                                                $barClass = 'bg-success';
                                            } elseif ($project['percentage'] >= 75) {
                                                $barClass = 'bg-info';
                                            } elseif ($project['percentage'] >= 50) {
                                                $barClass = '';
                                            } elseif ($project['percentage'] >= 25) {
                                                $barClass = 'bg-warning';
                                            }
                                            ?>
                                            <div class="progress-bar <?php echo $barClass; ?>" role="progressbar"
                                                style="width: <?php echo $project['percentage']; ?>%"
                                                aria-valuenow="<?php echo $project['percentage']; ?>" aria-valuemin="0"
                                                aria-valuemax="100">
                                            </div>
                                        </div>
                                    <?php endforeach; ?>
                                <?php else: ?>
                                    <div class="text-center text-muted">
                                        <p>No projects found.</p>
                                    </div>
                                <?php endif; ?>

                                <div class="mt-3 text-center">
                                    <a href="<?php echo base_url('admin/active_projects'); ?>"
                                        class="btn btn-sm btn-primary">
                                        <i class="fas fa-list fa-sm"></i> View All Projects
                                    </a>
                                </div>
                            </div>
                        </div>

                    </div>

                    <div class="col-lg-6 mb-4">

                        <!-- Cron Job Status -->
                        <div class="card shadow mb-4">
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">Automated Tasks Status</h6>
                                <div class="dropdown no-arrow">
                                    <a class="dropdown-toggle" href="#" role="button" id="cronDropdown"
                                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                                    </a>
                                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                                        aria-labelledby="cronDropdown">
                                        <div class="dropdown-header">Cron Actions:</div>
                                        <a class="dropdown-item" href="#" id="runCronNow">Run All Tasks Now</a>
                                        <a class="dropdown-item" href="#" id="viewCronLogs">View Detailed Logs</a>
                                        <div class="dropdown-divider"></div>
                                        <a class="dropdown-item" href="#" id="setupCronHelp">Setup Help</a>
                                    </div>
                                </div>
                            </div>
                            <div class="card-body">
                                <div class="mb-3">
                                    <p>Status of automated tasks that run on a schedule. These tasks handle important
                                        functions like sending birthday wishes and payment reminders.</p>
                                </div>

                            <div class="table-responsive">
                                <table class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Date/Time</th>
                                            <th>Preview</th>
                                            <th>Actions</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <?php if (empty($recent_logs)): ?>
                                        <tr>
                                            <td colspan="4" class="text-center">No logs found</td>
                                        </tr>
                                        <?php else: ?>
                                            <?php foreach ($recent_logs as $log): ?>
                                            <tr>
                                                <td><?php echo $log['id']; ?></td>
                                                <td><?php echo date('M d, Y H:i:s', strtotime($log['created_at'])); ?></td>
                                                <td>
                                                    <?php
                                                    $preview = substr($log['log_content'], 0, 100);
                                                    echo htmlspecialchars($preview) . (strlen($log['log_content']) > 100 ? '...' : '');
                                                    ?>
                                                </td>
                                                <td>
                                                    <a href="<?php echo base_url('crontest/view_log/' . $log['id']); ?>" class="btn btn-info btn-sm mr-1">
                                                        <i class="fas fa-eye"></i> View
                                                    </a>
                                                    <button class="btn btn-danger btn-sm delete-log" data-id="<?php echo $log['id']; ?>">
                                                        <i class="fas fa-trash"></i> Delete
                                                    </button>
                                                </td>
                                            </tr>
                                            <?php endforeach; ?>
                                        <?php endif; ?>
                                    </tbody>
                                </table>
                            </div>

                                <div class="mt-3">
                                    <h6 class="font-weight-bold">Cron Command for Shared Hosting</h6>
                                    <div class="bg-light p-2 rounded">
                                        <code>curl -s "<?php echo base_url('cron/master_cron'); ?>?token=8c6c7cf9698390d2f9e9b0189ff3434d" > /dev/null</code>
                                    </div>
                                    <small class="text-muted">Set this command to run daily in your hosting control
                                        panel's cron job section.</small>
                                </div>
                            </div>
                        </div>

                        <!-- Cron Job Logs -->
                        <div class="card shadow mb-4">
                            <div class="card-header py-3">
                                <h6 class="m-0 font-weight-bold text-primary">Latest Automated Task Log</h6>
                            </div>
                            <div class="card-body">
                                <div class="bg-light p-3 rounded" style="max-height: 200px; overflow-y: auto;">
                                    <pre
                                        style="white-space: pre-wrap; font-size: 12px;"><?php echo htmlspecialchars($latest_cron_log); ?></pre>
                                </div>
                            </div>
                        </div>

                    </div>
                </div>

                <!-- ==================== ArknoxMonitor Client Overview ==================== -->
                <div class="row">
                    <div class="col-12">
                        <div class="card shadow mb-4">
                            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                                <h6 class="m-0 font-weight-bold text-primary">
                                    <i class="fas fa-server mr-1"></i> HTTP Monitor — Client Overview
                                </h6>
                                <span class="text-xs text-muted" id="monitorLastRefreshed"></span>
                            </div>
                            <div class="card-body p-0">
                                <?php if (empty($monitor_clients)): ?>
                                    <div class="p-4 text-center text-muted">
                                        <i class="fas fa-plug fa-2x mb-2"></i>
                                        <p class="mb-0">No clients have a monitor URL assigned yet. Go to
                                            <a href="<?php echo base_url('admin/users'); ?>">Users</a> to assign one.</p>
                                    </div>
                                <?php else: ?>
                                    <div class="table-responsive">
                                        <table class="table table-bordered table-hover mb-0" id="monitorTable">
                                            <thead class="thead-light">
                                                <tr>
                                                    <th>Client</th>
                                                    <th>Health</th>
                                                    <th>Requests <small class="text-muted">(this month)</small></th>
                                                    <th>Avg Response</th>
                                                    <th>Billing</th>
                                                    <th>Status</th>
                                                    <th>Actions</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                <?php foreach ($monitor_clients as $client): ?>
                                                <tr id="monitor-row-<?php echo $client['id']; ?>">
                                                    <td>
                                                        <div class="font-weight-bold"><?php echo htmlspecialchars($client['first_name'] . ' ' . $client['last_name']); ?></div>
                                                        <small class="text-muted"><?php echo htmlspecialchars($client['email']); ?></small>
                                                    </td>
                                                    <td class="monitor-health" data-uid="<?php echo $client['id']; ?>">
                                                        <span class="text-muted"><i class="fas fa-circle-notch fa-spin"></i></span>
                                                    </td>
                                                    <td class="monitor-requests" data-uid="<?php echo $client['id']; ?>">
                                                        <span class="text-muted">—</span>
                                                    </td>
                                                    <td class="monitor-avg" data-uid="<?php echo $client['id']; ?>">
                                                        <span class="text-muted">—</span>
                                                    </td>
                                                    <td class="monitor-billing" data-uid="<?php echo $client['id']; ?>">
                                                        <span class="text-muted">—</span>
                                                    </td>
                                                    <td class="monitor-status" data-uid="<?php echo $client['id']; ?>">
                                                        <span class="text-muted">—</span>
                                                    </td>
                                                    <td class="monitor-actions" data-uid="<?php echo $client['id']; ?>">
                                                        <span class="text-muted">—</span>
                                                    </td>
                                                </tr>
                                                <?php endforeach; ?>
                                            </tbody>
                                        </table>
                                    </div>
                                <?php endif; ?>
                            </div>
                        </div>
                    </div>
                </div>
                <!-- End ArknoxMonitor Client Overview -->

            </div>
            <!-- container-fluid -->

            <?php $this->load->view('admin/footer'); ?>
        </div>
    </div>

    <a class="scroll-to-top rounded" href="#page-top">
        <i class="fas fa-angle-up"></i>
    </a>
    <!-- Bootstrap core JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>

    <!-- Core plugin JavaScript-->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery-easing/jquery.easing.min.js"></script>

    <!-- Custom scripts for all pages-->
    <script src="<?php echo base_url(); ?>assets/admin/js/sb-admin-2.min.js"></script>

    <!-- Page level plugins -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>

    <!-- Page level custom scripts -->
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/datatables-demo.js"></script>

    <!-- Page level plugins -->
    <script src="<?php echo base_url(); ?>assets/admin/vendor/chart.js/Chart.min.js"></script>

    <!-- Page level custom scripts -->
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-user-registrations.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-revenue-demo.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-payment-status-pie.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-payment-comparison-pie.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-project-status-pie.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-website-content-bar.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-revenue-registrations-line.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-message-activity-line.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-user-registration-pie.js"></script>
    <script src="<?php echo base_url(); ?>assets/admin/js/demo/chart-payment-method-bar.js"></script>

    <!-- SweetAlert2 for better alerts -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <script>
        $(document).ready(function () {
            // Handle chart refresh
            $('#refreshRegistrationChart, #refreshRevenueChart, #refreshPaymentStatusChart, #refreshPaymentComparisonChart, #refreshProjectStatusChart, #refreshWebsiteContentChart, #refreshRevenueRegistrationsChart, #refreshMessageActivityChart, #refreshUserRegistrationPieChart, #refreshPaymentMethodChart').on('click', function (e) {
                e.preventDefault();

                Swal.fire({
                    title: 'Refreshing Data...',
                    text: 'Please wait while we update the chart data.',
                    allowOutsideClick: false,
                    didOpen: () => {
                        Swal.showLoading();
                        // Reload the page to refresh the data
                        location.reload();
                    }
                });
            });

            // Handle cron job actions
            $('#runCronNow').on('click', function (e) {
                e.preventDefault();

                Swal.fire({
                    title: 'Run Automated Tasks',
                    text: 'This will execute all scheduled tasks now. Continue?',
                    icon: 'question',
                    showCancelButton: true,
                    confirmButtonText: 'Yes, Run Now',
                    cancelButtonText: 'Cancel'
                }).then((result) => {
                    if (result.isConfirmed) {
                        Swal.fire({
                            title: 'Running Tasks...',
                            text: 'Please wait while the tasks are being executed.',
                            allowOutsideClick: false,
                            didOpen: () => {
                                Swal.showLoading();

                                // Make AJAX call to run cron jobs
                                $.ajax({
                                    url: '<?php echo base_url("cron/master_cron"); ?>?token=8c6c7cf9698390d2f9e9b0189ff3434d',
                                    type: 'GET',
                                    success: function (response) {
                                        Swal.fire({
                                            title: 'Tasks Completed',
                                            text: 'All automated tasks have been executed successfully.',
                                            icon: 'success',
                                            confirmButtonText: 'Reload Page'
                                        }).then(() => {
                                            location.reload();
                                        });
                                    },
                                    error: function () {
                                        Swal.fire({
                                            title: 'Error',
                                            text: 'There was an error running the tasks. Please check the logs.',
                                            icon: 'error'
                                        });
                                    }
                                });
                            }
                        });
                    }
                });
            });

            $('#viewCronLogs').on('click', function (e) {
                e.preventDefault();

                // Show modal with logs
                Swal.fire({
                    title: 'Automated Task Logs',
                    html: '<div style="max-height: 400px; overflow-y: auto;"><pre style="text-align: left; white-space: pre-wrap;">' +
                        <?php echo json_encode(htmlspecialchars($latest_cron_log)); ?> +
                        '</pre></div>',
                    width: '80%',
                    confirmButtonText: 'Close'
                });
            });

            $('#setupCronHelp').on('click', function (e) {
                e.preventDefault();

                // Show setup help
                Swal.fire({
                    title: 'Cron Job Setup Help',
                    html: `
                        <div style="text-align: left;">
                            <p>To set up the automated tasks in your shared hosting environment:</p>
                            <ol>
                                <li>Log in to your hosting control panel (cPanel, Plesk, etc.)</li>
                                <li>Find the "Cron Jobs" or "Scheduled Tasks" section</li>
                                <li>Create a new cron job with the following settings:</li>
                            </ol>
                            <p><strong>Command to run:</strong></p>
                            <div class="bg-light p-2 rounded mb-3">
                                <code>curl -s "<?php echo base_url('cron/master_cron'); ?>?token=8c6c7cf9698390d2f9e9b0189ff3434d" > /dev/null</code>
                            </div>

                            <p><strong>Frequency:</strong></p>
                            <div class="bg-light p-2 rounded mb-3">
                                <code>0 0 * * *</code> (Daily at midnight)
                            </div>

                            <p><strong>Cron Format Explanation:</strong></p>
                            <table class="table table-bordered table-sm">
                                <tr>
                                    <th>Field</th>
                                    <th>Value</th>
                                    <th>Meaning</th>
                                </tr>
                                <tr>
                                    <td>Minute</td>
                                    <td>0</td>
                                    <td>At minute 0</td>
                                </tr>
                                <tr>
                                    <td>Hour</td>
                                    <td>0</td>
                                    <td>At hour 0 (midnight)</td>
                                </tr>
                                <tr>
                                    <td>Day of Month</td>
                                    <td>*</td>
                                    <td>Every day</td>
                                </tr>
                                <tr>
                                    <td>Month</td>
                                    <td>*</td>
                                    <td>Every month</td>
                                </tr>
                                <tr>
                                    <td>Day of Week</td>
                                    <td>*</td>
                                    <td>Every day of week</td>
                                </tr>
                            </table>

                            <p><strong>Alternative Schedules:</strong></p>
                            <ul>
                                <li><code>*/30 * * * *</code> - Every 30 minutes</li>
                                <li><code>0 */6 * * *</code> - Every 6 hours</li>
                                <li><code>0 8 * * *</code> - Daily at 8:00 AM</li>
                                <li><code>0 0 * * 0</code> - Weekly on Sunday at midnight</li>
                            </ul>

                            <p>This will automatically handle all scheduled tasks including:</p>
                            <ul>
                                <li>Sending birthday wishes to users</li>
                                <li>Sending payment reminders for pending payments</li>
                            </ul>

                            <p><a href="<?php echo base_url('crontest'); ?>" class="btn btn-primary btn-sm mt-2">Visit Cron Testing Area</a></p>
                        </div>
                    `,
                    width: '80%',
                    confirmButtonText: 'Got it!'
                });
            });
        });
    </script>

    <script>
        $(document).ready(function() {
            // Copy cron command to clipboard
            $('#copyCronCommand').on('click', function(e) {
                e.preventDefault();
                const command = $('#fullCronCommand').text();

                // Create a temporary textarea element
                const textarea = document.createElement('textarea');
                textarea.value = command;
                document.body.appendChild(textarea);

                // Select and copy the text
                textarea.select();
                document.execCommand('copy');

                // Remove the textarea
                document.body.removeChild(textarea);

                // Show a success message
                alert('Cron command copied to clipboard!');
            });

            // Delete log with confirmation
            $('.delete-log').on('click', function() {
                const logId = $(this).data('id');
                if (confirm('Are you sure you want to delete log #' + logId + '? This action cannot be undone.')) {
                    window.location.href = '<?php echo base_url('crontest/delete_log/'); ?>' + logId;
                }
            });
        });
    </script>

    <!-- JavaScript for Notifications -->
    <?php $this->load->view('admin/script'); ?>

    <?php if (!empty($monitor_clients)): ?>
    <script>
    (function () {
        const BASE = '<?php echo rtrim(base_url(), '/'); ?>';
        const NOW  = new Date();
        const year  = NOW.getFullYear();
        const month = NOW.getMonth() + 1;
        const clients = <?php echo json_encode(array_map(function($c) {
            return ['id' => (int)$c['id'], 'name' => $c['first_name'] . ' ' . $c['last_name']];
        }, $monitor_clients)); ?>;

        function statusBadge(status) {
            const map = {
                paid:         'badge-success',
                pending:      'badge-warning',
                unpaid:       'badge-danger',
                accumulating: 'badge-info',
            };
            const label = status === 'accumulating' ? 'In Progress' : (status || '—');
            return `<span class="badge ${map[status] || 'badge-secondary'}">${label}</span>`;
        }

        function actionButtons(uid, status, y, m) {
            if (status === 'accumulating') {
                return '<small class="text-muted">Month in progress</small>';
            }
            let btns = '';
            if (status !== 'paid') {
                btns += `<button class="btn btn-success btn-sm mr-1" onclick="monitorAction(${uid},'mark-paid',${y},${m})">
                            <i class="fas fa-check"></i> Mark Paid
                         </button>`;
            }
            if (status === 'paid') {
                btns += `<button class="btn btn-warning btn-sm" onclick="monitorAction(${uid},'mark-unpaid',${y},${m})">
                            <i class="fas fa-undo"></i> Mark Unpaid
                         </button>`;
            }
            return btns || '<span class="text-muted">—</span>';
        }

        async function fetchProxy(uid, ep, extraParams = '') {
            const url = `${BASE}/admin/monitor_proxy/${uid}?ep=${ep}&year=${year}&month=${month}${extraParams}`;
            const res = await fetch(url);
            return res.json();
        }

        async function loadClient(uid) {
            let healthHtml = '', requestsHtml = '', avgHtml = '', billingHtml = '', statusHtml = '', actionsHtml = '';

            try {
                const [health, invoice] = await Promise.all([
                    fetchProxy(uid, 'health'),
                    fetchProxy(uid, 'invoice'),
                ]);

                // Health
                if (health.status === 'healthy') {
                    healthHtml = `<span class="badge badge-success"><i class="fas fa-check-circle"></i> Healthy</span>
                                  <small class="d-block text-muted">${health.ping_ms} ms</small>`;
                } else {
                    healthHtml = `<span class="badge badge-danger"><i class="fas fa-times-circle"></i> Down</span>`;
                }

                // Invoice data
                if (invoice.success && invoice.invoice) {
                    const inv = invoice.invoice;
                    const reqs = (inv.request_count || 0).toLocaleString();
                    requestsHtml = `<strong>${reqs}</strong>
                                    <small class="d-block text-muted">overage: ${(inv.overage_requests || 0).toLocaleString()}</small>`;
                    avgHtml      = `${inv.avg_response_ms || 0} ms`;
                    billingHtml  = `<strong>$${parseFloat(inv.total_usd || 0).toFixed(2)}</strong>
                                    <small class="d-block text-muted">base $${parseFloat(inv.base_rent_usd || 7).toFixed(2)} + $${parseFloat(inv.overage_amount || 0).toFixed(3)} overage</small>`;
                    statusHtml   = statusBadge(inv.status);
                    actionsHtml  = actionButtons(uid, inv.status, inv.period.year, inv.period.month);
                } else {
                    requestsHtml = avgHtml = billingHtml = statusHtml = actionsHtml = '<span class="text-warning">No data</span>';
                }
            } catch (e) {
                healthHtml = requestsHtml = avgHtml = billingHtml = statusHtml =
                    '<span class="text-danger"><i class="fas fa-exclamation-triangle"></i> Error</span>';
                actionsHtml = '';
            }

            document.querySelector(`.monitor-health[data-uid="${uid}"]`).innerHTML   = healthHtml;
            document.querySelector(`.monitor-requests[data-uid="${uid}"]`).innerHTML = requestsHtml;
            document.querySelector(`.monitor-avg[data-uid="${uid}"]`).innerHTML      = avgHtml;
            document.querySelector(`.monitor-billing[data-uid="${uid}"]`).innerHTML  = billingHtml;
            document.querySelector(`.monitor-status[data-uid="${uid}"]`).innerHTML   = statusHtml;
            document.querySelector(`.monitor-actions[data-uid="${uid}"]`).innerHTML  = actionsHtml;
        }

        window.monitorAction = function (uid, action, y, m) {
            const label = action === 'mark-paid' ? 'Mark Paid' : 'Mark Unpaid';
            Swal.fire({
                title: label + '?',
                text: `Update invoice ${y}-${String(m).padStart(2,'0')} for this client.`,
                icon: 'question',
                showCancelButton: true,
                confirmButtonText: 'Yes',
            }).then(result => {
                if (!result.isConfirmed) return;
                const fd = new FormData();
                fd.append('action', action);
                fd.append('year', y);
                fd.append('month', m);
                fetch(`${BASE}/admin/monitor_action/${uid}`, { method: 'POST', body: fd })
                    .then(r => r.json())
                    .then(data => {
                        if (data.success) {
                            Swal.fire('Done!', `Invoice marked as ${action === 'mark-paid' ? 'paid' : 'unpaid'}.`, 'success');
                            loadClient(uid);
                        } else {
                            Swal.fire('Error', data.error || 'Action failed', 'error');
                        }
                    })
                    .catch(() => Swal.fire('Error', 'Network error', 'error'));
            });
        };

        // Load all clients in parallel on page load
        Promise.all(clients.map(c => loadClient(c.id))).then(() => {
            const el = document.getElementById('monitorLastRefreshed');
            if (el) el.textContent = 'Updated ' + new Date().toLocaleTimeString();
        });
    })();
    </script>
    <?php endif; ?>

</body>

</html>