<?php
start_css();
?>
<style>
/* Birthday card animations */
@keyframes confetti-fall {
    0% {
        transform: translateY(0) rotate(0deg);
        opacity: 1;
    }
    100% {
        transform: translateY(20px) rotate(90deg);
        opacity: 0;
    }
}

@keyframes float {
    0% {
        transform: translateY(0px);
    }
    50% {
        transform: translateY(-5px);
    }
    100% {
        transform: translateY(0px);
    }
}

@keyframes sparkle {
    0% {
        opacity: 0.2;
        transform: scale(1);
    }
    50% {
        opacity: 1;
        transform: scale(1.2);
    }
    100% {
        opacity: 0.2;
        transform: scale(1);
    }
}

@keyframes rainbow-text {
    0% {
        background-position: 0% 50%;
    }
    50% {
        background-position: 100% 50%;
    }
    100% {
        background-position: 0% 50%;
    }
}

#birthday-card {
    max-width: 98%;
    margin: 0 auto 1rem auto;
    background: linear-gradient(135deg, #f8f9fc 0%, #ffffff 100%);
    border-radius: 15px;
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.08);
    overflow: hidden;
    position: relative;
    border: none;
    padding: 0;
}

#birthday-card::before {
    content: "";
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: linear-gradient(45deg,
            rgba(255, 107, 107, 0.05) 0%,
            rgba(255, 204, 92, 0.05) 25%,
            rgba(136, 216, 176, 0.05) 50%,
            rgba(78, 115, 223, 0.05) 75%,
            rgba(255, 107, 107, 0.05) 100%);
    z-index: 0;
}

#birthday-card .card-body {
    position: relative;
    z-index: 1;
    padding: 0.8rem;
}

.birthday-card-content {
    display: flex;
    align-items: center;
}

.birthday-image-container {
    position: relative;
    margin-right: 15px;
    animation: float 3s ease-in-out infinite;
}

.birthday-image {
    width: 70px;
    height: 70px;
    border-radius: 10px;
    object-fit: cover;
    box-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
}

.sparkle {
    position: absolute;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background-color: #ffcc5c;
    z-index: 2;
}

.sparkle:nth-child(1) {
    top: -5px;
    left: -5px;
    animation: sparkle 2s infinite;
    background-color: #ff6b6b;
}

.sparkle:nth-child(2) {
    top: -5px;
    right: -5px;
    animation: sparkle 2s infinite 0.4s;
    background-color: #ffcc5c;
}

.sparkle:nth-child(3) {
    bottom: -5px;
    left: -5px;
    animation: sparkle 2s infinite 0.8s;
    background-color: #88d8b0;
}

.sparkle:nth-child(4) {
    bottom: -5px;
    right: -5px;
    animation: sparkle 2s infinite 1.2s;
    background-color: #4e73df;
}

.birthday-message {
    flex: 1;
}

.birthday-text {
    background: linear-gradient(90deg, #ff6b6b, #ffcc5c, #88d8b0, #4e73df, #ff6b6b);
    background-size: 200% auto;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    font-weight: bold;
    font-size: 1.2rem;
    animation: rainbow-text 3s linear infinite;
    margin-bottom: 0.3rem;
}

.birthday-subtitle {
    font-size: 0.9rem;
    color: #5a5c69;
    margin-bottom: 0.3rem;
}

.confetti-container {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    z-index: 0;
}

.confetti {
    position: absolute;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    animation: confetti-fall 3s infinite linear;
}

.confetti:nth-child(1) {
    left: 10%;
    top: 0;
    background-color: #ff6b6b;
    animation-delay: 0s;
}

.confetti:nth-child(2) {
    left: 20%;
    top: 0;
    background-color: #ffcc5c;
    animation-delay: 0.3s;
}

.confetti:nth-child(3) {
    left: 30%;
    top: 0;
    background-color: #88d8b0;
    animation-delay: 0.6s;
}

.confetti:nth-child(4) {
    left: 40%;
    top: 0;
    background-color: #4e73df;
    animation-delay: 0.9s;
}

.confetti:nth-child(5) {
    left: 50%;
    top: 0;
    background-color: #ff6b6b;
    animation-delay: 1.2s;
}

.confetti:nth-child(6) {
    left: 60%;
    top: 0;
    background-color: #ffcc5c;
    animation-delay: 1.5s;
}

.confetti:nth-child(7) {
    left: 70%;
    top: 0;
    background-color: #88d8b0;
    animation-delay: 1.8s;
}

.confetti:nth-child(8) {
    left: 80%;
    top: 0;
    background-color: #4e73df;
    animation-delay: 2.1s;
}

.confetti:nth-child(9) {
    left: 90%;
    top: 0;
    background-color: #ff6b6b;
    animation-delay: 2.4s;
}

.close-btn {
    position: absolute;
    top: 8px;
    right: 8px;
    background: transparent;
    border: none;
    color: #858796;
    font-size: 1rem;
    cursor: pointer;
    z-index: 10;
    opacity: 0.7;
    transition: opacity 0.2s;
}

.close-btn:hover {
    opacity: 1;
}
</style>
<?php
end_css();
?>

<!-- Page Heading -->
<div class="d-sm-flex align-items-center justify-content-between mb-4">
    <h1 class="h3 mb-0 text-gray-800">Dashboard</h1>
    <a href="<?php echo base_url('dashboard/generate_payment_report'); ?>"
        class="d-none d-sm-inline-block btn btn-sm btn-primary shadow-sm"><i
            class="fas fa-download fa-sm text-white-50"></i> Generate Payment Report</a>
</div>

<?php if (isset($birthday) && isset($birthday['is_birthday']) && $birthday['is_birthday']): ?>
    <!-- Birthday Message -->
    <div class="card mb-3" id="birthday-card">
        <button type="button" class="close-btn"
            onclick="document.getElementById('birthday-card').style.display='none';">
            <i class="fas fa-times"></i>
        </button>

        <div class="confetti-container">
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
            <div class="confetti"></div>
        </div>

        <div class="card-body">
            <div class="birthday-card-content">
                <div class="birthday-image-container">
                    <div class="sparkle"></div>
                    <div class="sparkle"></div>
                    <div class="sparkle"></div>
                    <div class="sparkle"></div>
                    <img src="https://media.giphy.com/media/g5R9dok94mrIvplmZd/giphy.gif"
                        alt="Birthday Cake" class="birthday-image">
                </div>

                <div class="birthday-message">
                    <div class="birthday-text">
                        🎉 Happy Birthday, <?php echo $user_name; ?>! 🎉
                    </div>
                    <div class="birthday-subtitle">
                        Wishing you an amazing <?php echo $birthday['age'] . $birthday['age_suffix']; ?>
                        birthday! May your day be filled with joy and happiness.
                    </div>
                </div>
            </div>
        </div>
    </div>
<?php endif; ?>

<!-- Content Row -->
<div class="row">

    <!-- Earnings (Monthly) Card Example -->
    <div class="col-xl-3 col-md-6 col-sm-6 mb-4">
        <div class="card border-left-primary shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-primary text-uppercase mb-1">
                            Total Projects</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            <?php echo $total_projects; ?>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-file fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Earnings (Monthly) Card Example -->
    <div class="col-xl-3 col-md-6 col-sm-6 mb-4">
        <div class="card border-left-success shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-success text-uppercase mb-1">
                            Completed Projects</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            <?php echo $completed_projects; ?>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-check-circle fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Payment Progress Card -->
    <div class="col-xl-3 col-md-6 col-sm-6 mb-4">
        <div class="card border-left-info shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-info text-uppercase mb-1">Payment
                            Progress
                        </div>
                        <div class="row no-gutters align-items-center">
                            <div class="col-auto">
                                <div class="h5 mb-0 mr-3 font-weight-bold text-gray-800">
                                    <?php echo $payment_progress['percentage']; ?>%
                                </div>
                            </div>
                            <div class="col">
                                <div class="progress progress-sm mr-2">
                                    <div class="progress-bar bg-info" role="progressbar"
                                        style="width: <?php echo $payment_progress['percentage']; ?>%"
                                        aria-valuenow="<?php echo $payment_progress['percentage']; ?>"
                                        aria-valuemin="0" aria-valuemax="100"></div>
                                </div>
                            </div>
                        </div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-rupee-sign fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <!-- Pending Requests Card Example -->
    <div class="col-xl-3 col-md-6 col-sm-6 mb-4">
        <div class="card border-left-warning shadow h-100 py-2">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-warning text-uppercase mb-1">
                            Pending Requests</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800">
                            ₹<?php echo number_format($pending_payments, 2); ?></div>
                    </div>
                    <div class="col-auto">
                        <i class="fas fa-credit-card fa-2x text-gray-300"></i>
                    </div>
                </div>
            </div>
        </div>
    </div>
</div>

<!-- Content Row -->

<div class="row">

    <!-- Payment Timeline Chart -->
    <div class="col-xl-8 col-lg-7">
        <div class="card shadow mb-4">
            <!-- Card Header -->
            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                <h6 class="m-0 font-weight-bold text-primary">Payment Timeline</h6>
                <div class="dropdown no-arrow">
                    <a class="dropdown-toggle" href="#" role="button" id="dropdownMenuLink"
                        data-toggle="dropdown" aria-haspopup="true" aria-expanded="false">
                        <i class="fas fa-ellipsis-v fa-sm fa-fw text-gray-400"></i>
                    </a>
                    <div class="dropdown-menu dropdown-menu-right shadow animated--fade-in"
                        aria-labelledby="dropdownMenuLink">
                        <div class="dropdown-header">Chart Options:</div>
                        <a class="dropdown-item" href="<?php echo base_url('dashboard/generate_payment_report'); ?>">Download Report</a>
                    </div>
                </div>
            </div>
            <!-- Card Body -->
            <div class="card-body">
                <div class="chart-area" style="height: 400px; min-height: 400px;">
                    <canvas id="paymentTimelineChart"></canvas>
                </div>
                <hr>
                <div class="small text-center text-muted">
                    Shows your payment schedule and completion status over time
                </div>
            </div>
        </div>
    </div>

    <!-- Project Status Chart -->
    <div class="col-xl-4 col-lg-5">
        <div class="card shadow mb-4">
            <!-- Card Header -->
            <div class="card-header py-3 d-flex flex-row align-items-center justify-content-between">
                <h6 class="m-0 font-weight-bold text-primary">Project Status</h6>
            </div>
            <!-- Card Body -->
            <div class="card-body">
                <div class="chart-pie pt-4 pb-2">
                    <canvas id="projectStatusChart"></canvas>
                </div>
                <div class="mt-4 text-center small">
                    <span class="mr-2">
                        <i class="fas fa-circle text-success"></i> Completed
                    </span>
                    <span class="mr-2">
                        <i class="fas fa-circle text-info"></i> In Progress
                    </span>
                    <span class="mr-2">
                        <i class="fas fa-circle text-warning"></i> On Hold
                    </span>
                    <span class="mr-2">
                        <i class="fas fa-circle text-secondary"></i> Pending
                    </span>
                </div>
            </div>
        </div>
    </div>

</div>

<!-- Content Row -->
<div class="row">

    <!-- Content Column -->
    <div class="col-lg-6 mb-4">

        <!-- Project Card Example -->
        <div class="card shadow mb-4">
            <div class="card-header py-3">
                <h6 class="m-0 font-weight-bold text-primary">Pending Payments</h6>
            </div>
            <div class="card-body" style="max-height: 300px; overflow-y: auto;">
                <?php if (!empty($project_status_pending_payments)): ?>
                    <?php foreach ($project_status_pending_payments as $payment): ?>
                        <h4 class="small font-weight-bold">
                            <?php echo htmlspecialchars($payment['project_name']); ?>
                            <span class="float-right">
                                <?php echo number_format($payment['amount'], 2) . ' ' . htmlspecialchars($payment['currency']); ?>
                            </span>
                        </h4>
                        <div class="progress mb-4">
                            <div class="progress-bar bg-warning" role="progressbar" style="width: 100%"
                                aria-valuenow="100" aria-valuemin="0" aria-valuemax="100">
                                Due: <?php echo date('M d, Y', strtotime($payment['payment_date'])); ?>
                            </div>
                        </div>
                    <?php endforeach; ?>
                <?php else: ?>
                    <p>No pending payments found.</p>
                <?php endif; ?>
            </div>
        </div>

        <!-- Project Progress Table (Showing Payment Progress) -->
        <div class="card shadow mb-4">
            <div class="card-header py-3">
                <h6 class="m-0 font-weight-bold text-primary">Project Progress</h6>
            </div>
            <div class="card-body">
                <?php if (!empty($project_progress)): ?>
                    <div class="table-responsive">
                        <table id="projectProgressTable" class="table table-bordered table-striped table-hover" width="100%" cellspacing="0">
                            <thead>
                                <tr>
                                    <th>Project Name</th>
                                    <th>Payment Progress</th>
                                    <th>Payment Status</th>
                                </tr>
                            </thead>
                            <tbody>
                                <?php foreach ($project_progress as $project): ?>
                                    <?php
                                    // Calculate payment progress percentage
                                    $progress_percentage = ($project['total_amount'] > 0)
                                        ? ($project['paid_amount'] / $project['total_amount'] * 100)
                                        : 0;
                                    $progress_percentage = round($progress_percentage, 0);

                                    // Determine color based on payment status
                                    $color_class = 'bg-warning'; // Default: pending
                                    if ($project['payment_status'] === 'success' || $progress_percentage == 100) {
                                        $color_class = 'bg-success'; // Paid or fully paid: green
                                    } elseif ($project['payment_status'] === 'pending' && $progress_percentage > 0) {
                                        $color_class = 'bg-info'; // Partial payment: blue
                                    } elseif ($project['total_amount'] == 0) {
                                        $color_class = 'bg-danger'; // No payments: red
                                    }
                                    ?>
                                    <tr>
                                        <td><?php echo htmlspecialchars($project['project_name']); ?></td>
                                        <td>
                                            <div class="progress">
                                                <div class="progress-bar <?php echo $color_class; ?>"
                                                    role="progressbar"
                                                    style="width: <?php echo $progress_percentage; ?>%"
                                                    aria-valuenow="<?php echo $progress_percentage; ?>"
                                                    aria-valuemin="0" aria-valuemax="100">
                                                    <?php echo $progress_percentage; ?>%
                                                </div>
                                            </div>
                                        </td>
                                        <td class="<?php echo $color_class; ?> text-white text-center">
                                            <?php
                                            echo $project['total_amount'] > 0
                                                ? htmlspecialchars(ucfirst($project['payment_status']))
                                                : 'No Payments';
                                            ?>
                                        </td>
                                    </tr>
                                <?php endforeach; ?>
                            </tbody>
                        </table>
                    </div>
                <?php else: ?>
                    <p>No payment progress found.</p>
                <?php endif; ?>
            </div>
        </div>

    </div>

    <div class="col-lg-6 mb-4">



        <!-- Payment Policy -->
        <div class="card shadow mb-4">
            <div class="card-header py-3">
                <h6 class="m-0 font-weight-bold text-primary">Payment Policy</h6>
            </div>
            <div class="card-body">
                <div class="text-center">
                    <img class="img-fluid px-3 px-sm-4 mt-3 mb-4" style="width: 15rem;"
                        src="<?php echo base_url() ?>/assets/images/log.svg" alt="...">
                </div>
                <p>Please note our payment policy: If the payment is not made on time, the project work
                    will be paused. You will have a grace period of 3 days to complete the payment. If
                    the payment is not received within this period, the project work will be stopped
                    until the payment is made.</p>
                <p>For more details, see this page: <a target="_blank" rel="nofollow"
                        href="<?php base_url() ?>/project-terms">Project Terms</a></p>
            </div>
        </div>
    </div>
</div>


<?php
start_js();
?>
<script>
$(document).ready(function() {
    // Set Chart.js defaults (v4 syntax)
    Chart.defaults.font.family = 'Nunito, -apple-system, system-ui, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif';
    Chart.defaults.color = '#858796';

    // Project Status data from PHP
    const projectStatusData = <?php echo json_encode($user_project_status); ?>;

    // Prepare data for project status chart
    const statusLabels = [];
    const statusData = [];
    const statusColors = [];
    const statusHoverColors = [];

    if (projectStatusData.completed > 0) {
        statusLabels.push('Completed');
        statusData.push(projectStatusData.completed);
        statusColors.push('#1cc88a');
        statusHoverColors.push('#17a673');
    }

    if (projectStatusData.in_progress > 0) {
        statusLabels.push('In Progress');
        statusData.push(projectStatusData.in_progress);
        statusColors.push('#36b9cc');
        statusHoverColors.push('#2c9faf');
    }

    if (projectStatusData.hold > 0) {
        statusLabels.push('On Hold');
        statusData.push(projectStatusData.hold);
        statusColors.push('#f6c23e');
        statusHoverColors.push('#dda20a');
    }

    if (projectStatusData.pending > 0) {
        statusLabels.push('Pending');
        statusData.push(projectStatusData.pending);
        statusColors.push('#858796');
        statusHoverColors.push('#6e707e');
    }

    // Project Status Pie Chart
    var ctx = document.getElementById("projectStatusChart");
    if (statusData.length > 0) {
        var projectStatusChart = new Chart(ctx, {
            type: 'doughnut',
            data: {
                labels: statusLabels,
                datasets: [{
                    data: statusData,
                    backgroundColor: statusColors,
                    hoverBackgroundColor: statusHoverColors,
                    hoverBorderColor: "rgba(234, 236, 244, 1)",
                }],
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                plugins: {
                    tooltip: {
                        backgroundColor: "rgb(255,255,255)",
                        bodyColor: "#858796",
                        borderColor: '#dddfeb',
                        borderWidth: 1,
                        padding: 15,
                        displayColors: false,
                        callbacks: {
                            label: function(context) {
                                var label = context.label || '';
                                var value = context.parsed;
                                var total = context.dataset.data.reduce((a, b) => a + b, 0);
                                var percentage = Math.round((value / total) * 100);
                                return label + ': ' + value + ' (' + percentage + '%)';
                            }
                        }
                    },
                    legend: {
                        display: false
                    }
                },
                cutout: '70%',
            },
        });
    } else {
        // Show message when no projects available
        ctx.style.display = 'none';
        ctx.parentNode.innerHTML = '<div class="text-center py-4"><i class="fas fa-project-diagram fa-3x text-gray-300 mb-3"></i><h6 class="text-gray-500">No Projects Yet</h6><p class="text-gray-400 small">Project status will appear here once you have active projects.</p></div>';
    }

    // Payment Timeline Chart
    var timelineData = <?php echo json_encode($user_payment_timeline); ?>;

    if (timelineData && timelineData.length > 0) {
        // Prepare chart data - each payment as a separate bar
        var timelineLabels = timelineData.map(function (item) {
            var date = new Date(item.payment_date);
            return date.toLocaleDateString('en-US', {
                month: 'short',
                day: 'numeric',
                year: 'numeric'
            });
        });

        var paymentAmounts = timelineData.map(function (item) {
            return item.amount;
        });

        // Create background colors - green for paid, red for pending
        var backgroundColors = timelineData.map(function (item) {
            return item.payment_status === 'success' ? 'rgba(28, 200, 138, 0.8)' : 'rgba(231, 74, 59, 0.8)';
        });

        var borderColors = timelineData.map(function (item) {
            return item.payment_status === 'success' ? 'rgba(28, 200, 138, 1)' : 'rgba(231, 74, 59, 1)';
        });

        var ctx2 = document.getElementById('paymentTimelineChart').getContext('2d');

        // Create gradient colors for bars
        var gradientGreen = ctx2.createLinearGradient(0, 0, 0, 400);
        gradientGreen.addColorStop(0, 'rgba(28, 200, 138, 0.8)');
        gradientGreen.addColorStop(1, 'rgba(28, 200, 138, 0.2)');

        var gradientRed = ctx2.createLinearGradient(0, 0, 0, 400);
        gradientRed.addColorStop(0, 'rgba(231, 74, 59, 0.8)');
        gradientRed.addColorStop(1, 'rgba(231, 74, 59, 0.2)');

        var gradientOrange = ctx2.createLinearGradient(0, 0, 0, 400);
        gradientOrange.addColorStop(0, 'rgba(255, 159, 64, 0.8)');
        gradientOrange.addColorStop(1, 'rgba(255, 159, 64, 0.2)');

        // Create individual bar colors based on status
        var barBackgrounds = timelineData.map(function(item) {
            return item.payment_status === 'success' ? gradientGreen : gradientRed;
        });

        var paymentTimelineChart = new Chart(ctx2, {
            type: 'bar',
            data: {
                labels: timelineLabels,
                datasets: [
                    {
                        label: 'Payment Amount',
                        data: paymentAmounts,
                        backgroundColor: barBackgrounds,
                        borderColor: borderColors,
                        borderWidth: 2,
                        borderRadius: 10,
                        borderSkipped: false,
                        barThickness: 'flex',
                        maxBarThickness: 60,
                    },
                    {
                        label: 'Trend Line',
                        data: paymentAmounts,
                        type: 'line',
                        borderColor: 'rgba(54, 162, 235, 1)',
                        backgroundColor: 'rgba(54, 162, 235, 0.1)',
                        borderWidth: 3,
                        pointRadius: 6,
                        pointHoverRadius: 8,
                        pointBackgroundColor: 'rgba(54, 162, 235, 1)',
                        pointBorderColor: '#fff',
                        pointBorderWidth: 2,
                        fill: false,
                        tension: 0.4,
                        order: 0
                    }
                ]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                plugins: {
                    tooltip: {
                        backgroundColor: 'rgba(0, 0, 0, 0.8)',
                        padding: 12,
                        titleColor: '#fff',
                        bodyColor: '#fff',
                        callbacks: {
                            title: function(context) {
                                var index = context[0].dataIndex;
                                var item = timelineData[index];
                                return item.project_name;
                            },
                            label: function(context) {
                                var index = context.dataIndex;
                                var item = timelineData[index];
                                var status = item.payment_status === 'success' ? '✓ Paid' : '⏳ Pending';
                                return [
                                    'Amount: ₹' + item.amount.toLocaleString(),
                                    'Status: ' + status,
                                    'Due Date: ' + new Date(item.payment_date).toLocaleDateString('en-IN'),
                                    'Label: ' + item.label
                                ];
                            }
                        }
                    },
                    legend: {
                        display: false
                    },
                    title: {
                        display: true,
                        text: 'Payment Schedule & Status',
                        font: {
                            size: 16,
                            weight: 'bold'
                        },
                        padding: 20
                    }
                },
                scales: {
                    x: {
                        title: {
                            display: true,
                            text: 'Payment Due Date',
                            font: {
                                weight: 'bold'
                            }
                        },
                        grid: {
                            display: false
                        },
                        ticks: {
                            maxRotation: 45,
                            minRotation: 45
                        }
                    },
                    y: {
                        beginAtZero: true,
                        title: {
                            display: true,
                            text: 'Amount (₹)',
                            font: {
                                weight: 'bold'
                            }
                        },
                        ticks: {
                            callback: function(value) {
                                return '₹' + value.toLocaleString('en-IN');
                            }
                        },
                        grid: {
                            color: "rgba(0, 0, 0, 0.05)",
                        }
                    }
                }
            }
        });
    } else {
        // Show message when no data available
        document.getElementById('paymentTimelineChart').style.display = 'none';
        document.querySelector('#paymentTimelineChart').parentNode.innerHTML =
            '<div class="text-center py-4"><i class="fas fa-chart-line fa-3x text-gray-300 mb-3"></i><h5 class="text-gray-500">No Payment Data Available</h5><p class="text-gray-400">Payment timeline will appear here once you have active projects.</p></div>';
    }

    // Initialize DataTables for Project Progress Table
    $('#projectProgressTable').DataTable({
        responsive: true,
        order: [[0, 'asc']], // Sort by Project Name ascending
        pageLength: 10,
        language: {
            search: "Search projects:",
            lengthMenu: "Show _MENU_ projects per page",
            info: "Showing _START_ to _END_ of _TOTAL_ projects",
            infoEmpty: "No projects found",
            infoFiltered: "(filtered from _MAX_ total projects)"
        },
        columnDefs: [
            { orderable: false, targets: 1 } // Disable sorting on Progress column
        ]
    });
});
</script>
<?php
end_js();
?>
