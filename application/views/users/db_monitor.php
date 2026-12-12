<?php
start_css();
?>
<style>
.monitor-stat-card { border-left: 4px solid; }
.monitor-stat-card.health  { border-color: #28a745; }
.monitor-stat-card.usage   { border-color: #007bff; }
.monitor-stat-card.queries { border-color: #6f42c1; }
.monitor-stat-card.avg     { border-color: #fd7e14; }

.invoice-table th { font-size: 0.82rem; font-weight: 600; }
.badge-paid    { background: #28a745; color: #fff; }
.badge-unpaid  { background: #dc3545; color: #fff; }
.badge-pending { background: #ffc107; color: #212529; }
.badge-status  { display: inline-block; padding: 3px 10px; border-radius: 12px; font-size: 0.78rem; font-weight: 600; }

.health-dot { width: 12px; height: 12px; border-radius: 50%; display: inline-block; margin-right: 6px; }
.health-dot.up   { background: #28a745; box-shadow: 0 0 6px #28a745; }
.health-dot.down { background: #dc3545; box-shadow: 0 0 6px #dc3545; }
.health-dot.loading { background: #ffc107; }

#daily-chart-container { position: relative; height: 220px; }

.cost-table td, .cost-table th { vertical-align: middle; font-variant-numeric: tabular-nums; }
.cost-table .item-hint { display: block; font-size: 0.78rem; color: #6c757d; font-weight: 400; }
.cost-table .num { text-align: right; white-space: nowrap; }
.cost-table tr.cost-total td { border-top: 2px solid #5a5c69; font-weight: 700; }
.cost-bar { height: 14px; border-radius: 7px; }
.cost-legend span { display: inline-flex; align-items: center; margin-right: 14px; font-size: 0.8rem; }
.cost-legend i { width: 10px; height: 10px; border-radius: 2px; display: inline-block; margin-right: 6px; }
.sim-result td { font-variant-numeric: tabular-nums; }
.sim-presets .btn { margin: 0 4px 6px 0; }
</style>
<?php end_css(); ?>

<?php if ($this->session->flashdata('monitor_success')): ?>
<div class="alert alert-success alert-dismissible fade show">
    <?php echo $this->session->flashdata('monitor_success'); ?>
    <button type="button" class="close" data-dismiss="alert">&times;</button>
</div>
<?php endif; ?>
<?php if ($this->session->flashdata('monitor_error')): ?>
<div class="alert alert-danger alert-dismissible fade show">
    <?php echo $this->session->flashdata('monitor_error'); ?>
    <button type="button" class="close" data-dismiss="alert">&times;</button>
</div>
<?php endif; ?>

<div class="d-flex justify-content-between align-items-center mb-3">
    <div>
        <h1 class="h3 mb-0 text-gray-800">Database Monitor</h1>
        <p class="mb-0 text-muted small">Live usage, health and billing for your database</p>
    </div>
    <div>
        <select id="monthPicker" class="form-control form-control-sm d-inline-block" style="width:auto;">
            <?php
            for ($i = 0; $i < 12; $i++) {
                $ts    = strtotime("-$i months");
                $y     = date('Y', $ts);
                $m     = date('n', $ts);
                $label = date('F Y', $ts);
                $sel   = ($i === 0) ? 'selected' : '';
                echo "<option value=\"$y,$m\" $sel>$label</option>";
            }
            ?>
        </select>
        <button class="btn btn-sm btn-primary ml-1" id="refreshBtn">
            <i class="fas fa-sync-alt"></i> Refresh
        </button>
    </div>
</div>

<?php if (!$monitor_url): ?>
<!-- No monitor URL assigned -->
<div class="card shadow mb-4">
    <div class="card-body text-center py-5">
        <i class="fas fa-database fa-3x text-gray-300 mb-3"></i>
        <h5 class="text-gray-500">No Database Monitor Assigned</h5>
        <p class="text-muted">Your account does not have a database monitor URL assigned yet.<br>
            Please contact the administrator to have one assigned to you.</p>
    </div>
</div>
<?php else: ?>

<!-- Health + Stat Cards -->
<div class="row mb-4" id="statsRow">
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card shadow h-100 py-2 monitor-stat-card health">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-uppercase mb-1 text-success">DB Health</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800" id="healthStatus">
                            <span class="health-dot loading"></span> Checking...
                        </div>
                        <small class="text-muted" id="healthPing"></small>
                    </div>
                    <div class="col-auto"><i class="fas fa-heartbeat fa-2x text-gray-300"></i></div>
                </div>
            </div>
        </div>
    </div>
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card shadow h-100 py-2 monitor-stat-card usage">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-uppercase mb-1 text-primary">Total Requests</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800" id="statQueries">—</div>
                        <small class="text-muted" id="statPeriod"></small>
                    </div>
                    <div class="col-auto"><i class="fas fa-database fa-2x text-gray-300"></i></div>
                </div>
            </div>
        </div>
    </div>
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card shadow h-100 py-2 monitor-stat-card queries">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-uppercase mb-1 text-purple">Total Time</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800" id="statTime">—</div>
                        <small class="text-muted">milliseconds</small>
                    </div>
                    <div class="col-auto"><i class="fas fa-clock fa-2x text-gray-300"></i></div>
                </div>
            </div>
        </div>
    </div>
    <div class="col-xl-3 col-md-6 mb-4">
        <div class="card shadow h-100 py-2 monitor-stat-card avg">
            <div class="card-body">
                <div class="row no-gutters align-items-center">
                    <div class="col mr-2">
                        <div class="text-xs font-weight-bold text-uppercase mb-1 text-warning">Avg Response Time</div>
                        <div class="h5 mb-0 font-weight-bold text-gray-800" id="statAvg">—</div>
                        <small class="text-muted">ms per request</small>
                    </div>
                    <div class="col-auto"><i class="fas fa-tachometer-alt fa-2x text-gray-300"></i></div>
                </div>
            </div>
        </div>
    </div>
</div>

<!-- Daily Chart + Invoice Side-by-Side -->
<div class="row">
    <!-- Daily Chart -->
    <div class="col-lg-7 mb-4">
        <div class="card shadow">
            <div class="card-header py-3">
                <h6 class="m-0 font-weight-bold text-primary">Daily Request Activity (Last 30 Days)</h6>
            </div>
            <div class="card-body">
                <div id="daily-chart-container">
                    <canvas id="dailyChart"></canvas>
                </div>
                <div id="chartLoading" class="text-center py-4 text-muted">
                    <i class="fas fa-spinner fa-spin"></i> Loading chart...
                </div>
            </div>
        </div>
    </div>

    <!-- Current Month Invoice -->
    <div class="col-lg-5 mb-4">
        <div class="card shadow">
            <div class="card-header py-3 d-flex justify-content-between align-items-center">
                <h6 class="m-0 font-weight-bold text-primary">Current Invoice</h6>
                <span id="invoiceStatusBadge"></span>
            </div>
            <div class="card-body" id="currentInvoiceBody">
                <div class="text-center py-4 text-muted">
                    <i class="fas fa-spinner fa-spin"></i> Loading invoice...
                </div>
            </div>
        </div>
    </div>
</div>

<!-- Cost Breakdown + Simulator -->
<div class="row">
    <div class="col-lg-7 mb-4">
        <div class="card shadow h-100">
            <div class="card-header py-3 d-flex justify-content-between align-items-center">
                <h6 class="m-0 font-weight-bold text-primary">Where your money goes</h6>
                <span class="small text-muted" id="breakdownPeriod"></span>
            </div>
            <div class="card-body" id="breakdownBody">
                <div class="text-center py-4 text-muted"><i class="fas fa-spinner fa-spin"></i> Loading...</div>
            </div>
        </div>
    </div>

    <div class="col-lg-5 mb-4">
        <div class="card shadow h-100">
            <div class="card-header py-3">
                <h6 class="m-0 font-weight-bold text-primary">Estimate a future bill</h6>
            </div>
            <div class="card-body">
                <p class="small text-muted mb-3">Pick how many requests you expect in a month. The bill is worked out with the same rates as your invoice.</p>
                <label for="simRequests" class="small font-weight-bold mb-1">Requests per month</label>
                <input type="number" min="0" step="1000" id="simRequests" class="form-control mb-2" disabled>
                <div class="sim-presets mb-3" id="simPresets"></div>
                <table class="table table-sm sim-result mb-2" id="simResult" width="100%">
                    <tbody></tbody>
                </table>
                <p class="small text-muted mb-0" id="simNote"></p>
            </div>
        </div>
    </div>
</div>

<!-- Invoice History -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Invoice History</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table class="table table-bordered invoice-table" id="invoiceTable" width="100%" cellspacing="0">
                <thead class="thead-light">
                    <tr>
                        <th>Period</th>
                        <th>Requests</th>
                        <th>Base Rent (₹)</th>
                        <th>DB Overage (₹)</th>
                        <th>R2 / Image (₹)</th>
                        <th>Subtotal (₹)</th>
                        <th>GST 18% (₹)</th>
                        <th>Payable (₹)</th>
                        <th>Status</th>
                        <th>Action</th>
                    </tr>
                </thead>
                <tbody id="invoiceTableBody">
                    <tr>
                        <td colspan="10" class="text-center text-muted py-3">
                            <i class="fas fa-spinner fa-spin"></i> Loading invoices...
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </div>
</div>

<!-- Payment Modal -->
<div class="modal fade" id="paymentModal" tabindex="-1" role="dialog">
    <div class="modal-dialog modal-dialog-centered" role="document">
        <div class="modal-content">
            <div class="modal-header">
                <h5 class="modal-title">Pay Invoice — <span id="payModalPeriod"></span></h5>
                <button type="button" class="close" data-dismiss="modal">&times;</button>
            </div>
            <div class="modal-body">
                <div class="bg-light rounded p-3 mb-3">
                    <div class="d-flex justify-content-between mb-1">
                        <span class="text-muted">Invoice Amount (INR):</span>
                        <strong id="payBaseUSD"></strong>
                    </div>
                    <div class="d-flex justify-content-between mb-1">
                        <span class="text-muted">GST (18%):</span>
                        <strong id="payGST"></strong>
                    </div>
                    <hr class="my-2">
                    <div class="d-flex justify-content-between">
                        <span class="font-weight-bold">Total Payable (INR):</span>
                        <strong class="text-primary" id="payTotal"></strong>
                    </div>
                </div>
                <p class="text-muted small mb-3">Select a payment gateway to proceed:</p>
                <div class="d-flex gap-3" style="gap: 12px;">
                    <?php if ($cf_active): ?>
                    <button class="btn btn-primary flex-fill" id="payCashfree">
                        <i class="fas fa-credit-card mr-1"></i> Cashfree
                        <span class="badge badge-light ml-1" style="font-size:0.7rem;">Recommended</span>
                    </button>
                    <?php endif; ?>
                    <?php if ($rzp_active): ?>
                    <button class="btn btn-outline-primary flex-fill" id="payRazorpay">
                        <i class="fas fa-credit-card mr-1"></i> Razorpay
                    </button>
                    <?php endif; ?>
                    <?php if (!$rzp_active && !$cf_active): ?>
                    <div class="alert alert-warning w-100">No payment gateway is configured. Please contact admin.</div>
                    <?php endif; ?>
                </div>
            </div>
        </div>
    </div>
</div>

<?php endif; // monitor_url check ?>

<?php
start_js();
?>
<script src="https://checkout.razorpay.com/v1/checkout.js"></script>
<script src="https://sdk.cashfree.com/js/v3/cashfree.js"></script>

<?php if ($monitor_url): ?>
<script>
const BASE_URL   = <?php echo json_encode(base_url()); ?>;
const PROXY_URL  = BASE_URL + 'users/db_monitor_proxy';
const CF_ACTIVE  = <?php echo json_encode((bool)$cf_active); ?>;
const CF_MODE    = <?php echo json_encode($cf_mode); ?>;
const RZP_ACTIVE = <?php echo json_encode((bool)$rzp_active); ?>;
const USD_TO_INR = <?php echo json_encode($usd_to_inr); ?>; // live rate, refreshed every hour

// Convert USD → INR string with 2 decimal places
function inr(usd) { return (parseFloat(usd || 0) * USD_TO_INR).toFixed(2); }
// INR + 18% GST
function inrWithGst(usd) { return (parseFloat(usd || 0) * USD_TO_INR * 1.18).toFixed(2); }
function gstAmount(usd)  { return (parseFloat(usd || 0) * USD_TO_INR * 0.18).toFixed(2); }

let currentYear, currentMonth, currentInvoice = null;
let dailyChart = null;

function getSelectedPeriod() {
    const val = document.getElementById('monthPicker').value.split(',');
    return { year: parseInt(val[0]), month: parseInt(val[1]) };
}

// ---- Health check ----
function loadHealth() {
    fetch(PROXY_URL + '?ep=health')
        .then(r => r.json())
        .then(data => {
            const dot = data.status === 'healthy' ? 'up' : 'down';
            const label = data.status === 'healthy' ? 'Healthy' : 'Unhealthy';
            document.getElementById('healthStatus').innerHTML =
                `<span class="health-dot ${dot}"></span> ${label}`;
            if (data.ping_ms !== null) {
                document.getElementById('healthPing').textContent = `Ping: ${data.ping_ms} ms`;
            }
        })
        .catch(() => {
            document.getElementById('healthStatus').innerHTML =
                '<span class="health-dot down"></span> Unreachable';
        });
}

// ---- Usage ----
function loadUsage(year, month) {
    document.getElementById('statQueries').textContent = '…';
    document.getElementById('statTime').textContent    = '…';
    document.getElementById('statAvg').textContent     = '…';

    fetch(`${PROXY_URL}?ep=usage&year=${year}&month=${month}`)
        .then(r => r.json())
        .then(data => {
            if (!data.success) return;
            document.getElementById('statPeriod').textContent =
                new Date(year, month - 1).toLocaleString('default', { month: 'long', year: 'numeric' });
            document.getElementById('statQueries').textContent =
                data.request_count.toLocaleString();
            document.getElementById('statTime').textContent =
                data.total_time_ms.toLocaleString();
            document.getElementById('statAvg').textContent =
                data.avg_response_ms + ' ms';
        })
        .catch(() => {
            document.getElementById('statQueries').textContent = 'Error';
        });
}

// ---- Daily chart ----
function loadDailyChart() {
    document.getElementById('chartLoading').style.display = 'block';
    document.getElementById('daily-chart-container').style.display = 'none';

    fetch(`${PROXY_URL}?ep=usage/daily&days=30`)
        .then(r => r.json())
        .then(data => {
            document.getElementById('chartLoading').style.display = 'none';
            document.getElementById('daily-chart-container').style.display = 'block';

            if (!data.success || !data.daily.length) return;

            const labels = data.daily.map(d => d.date).reverse();
            const counts = data.daily.map(d => d.request_count).reverse();

            if (dailyChart) dailyChart.destroy();
            const ctx = document.getElementById('dailyChart').getContext('2d');
            dailyChart = new Chart(ctx, {
                type: 'bar',
                data: {
                    labels,
                    datasets: [{
                        label: 'Requests',
                        data: counts,
                        backgroundColor: 'rgba(54, 115, 248, 0.7)',
                        borderRadius: 3,
                    }]
                },
                options: {
                    responsive: true,
                    maintainAspectRatio: false,
                    plugins: { legend: { display: false } },
                    scales: {
                        x: { ticks: { maxRotation: 45, font: { size: 10 } } },
                        y: { beginAtZero: true }
                    }
                }
            });
        })
        .catch(() => {
            document.getElementById('chartLoading').textContent = 'Failed to load chart data.';
        });
}

// ---- Invoice (single month) ----
function loadCurrentInvoice(year, month) {
    document.getElementById('currentInvoiceBody').innerHTML =
        '<div class="text-center py-4 text-muted"><i class="fas fa-spinner fa-spin"></i> Loading...</div>';
    document.getElementById('invoiceStatusBadge').innerHTML = '';

    fetch(`${PROXY_URL}?ep=invoice&year=${year}&month=${month}`)
        .then(r => r.json())
        .then(data => {
            if (!data.success) throw new Error('API error');
            const inv = data.invoice;
            currentInvoice = inv;
            renderBreakdown(inv, year, month);

            const status   = inv.status;
            const badgeMap = { paid: 'badge-paid', unpaid: 'badge-unpaid', accumulating: 'badge-secondary' };
            const badgeClass = badgeMap[status] || 'badge-pending';
            const badgeLabel = status === 'accumulating' ? 'IN PROGRESS' : status.toUpperCase();
            document.getElementById('invoiceStatusBadge').innerHTML =
                `<span class="badge-status ${badgeClass}">${badgeLabel}</span>`;

            let actionHtml = '';
            if (status === 'accumulating') {
                actionHtml = `
                <div class="alert alert-info mb-0 text-center">
                    <i class="fas fa-clock mr-1"></i> Month in progress — invoice will be available after the month ends.
                </div>`;
            } else if (status === 'paid') {
                actionHtml = `
                <div class="alert alert-success mb-0 text-center">
                    <i class="fas fa-check-circle mr-1"></i> Paid
                    ${inv.paid_at ? '<br><small>' + new Date(inv.paid_at).toLocaleDateString() + '</small>' : ''}
                </div>`;
            } else {
                actionHtml = `
                <button class="btn btn-success btn-block" id="invoicePayBtn"
                    data-year="${year}" data-month="${month}"
                    data-total="${inv.total_usd}">
                    <i class="fas fa-credit-card mr-1"></i> Pay Now
                </button>`;
            }

            const r2Total = parseFloat(inv.r2_overage_amount || 0);
            const r2Lines = r2Total > 0 ? `
                <div class="d-flex justify-content-between mb-1">
                    <span class="text-muted small">└ Storage overage</span><span class="small">₹${inr(inv.r2_storage_cost)}</span>
                </div>
                <div class="d-flex justify-content-between mb-1">
                    <span class="text-muted small">└ Class A ops overage</span><span class="small">₹${inr(inv.r2_class_a_cost)}</span>
                </div>
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted small">└ Class B ops overage</span><span class="small">₹${inr(inv.r2_class_b_cost)}</span>
                </div>` : '';

            const redisTotal = parseFloat(inv.redis_amount || 0);
            const redisLines = redisTotal > 0 ? `
                <div class="d-flex justify-content-between mb-1">
                    <span class="text-muted small">└ Commands</span><span class="small">₹${inr(inv.redis_command_cost)}</span>
                </div>
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted small">└ Peak memory</span><span class="small">₹${inr(inv.redis_storage_cost)}</span>
                </div>` : '';

            document.getElementById('currentInvoiceBody').innerHTML = `
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">Base Rent</span><strong>₹${inr(inv.base_rent_usd)}</strong>
                </div>
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">Requests</span><strong>${inv.request_count.toLocaleString()}</strong>
                </div>
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">DB Overage</span><strong>₹${inr(inv.overage_amount)}</strong>
                </div>
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">R2 / Image Overage</span><strong>₹${inr(r2Total)}</strong>
                </div>
                ${r2Lines}
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">Redis Overage</span><strong>₹${inr(redisTotal)}</strong>
                </div>
                ${redisLines}
                <hr>
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">Subtotal (INR)</span><strong>₹${inr(inv.total_usd)}</strong>
                </div>
                ${status !== 'accumulating' ? `
                <div class="d-flex justify-content-between mb-2">
                    <span class="text-muted">GST (18%)</span><strong>₹${gstAmount(inv.total_usd)}</strong>
                </div>
                <div class="d-flex justify-content-between mb-3">
                    <span class="text-muted font-weight-bold">Total Payable (INR)</span>
                    <strong class="text-primary">₹${inrWithGst(inv.total_usd)}</strong>
                </div>` : ''}
                ${actionHtml}
            `;

            // Wire up pay button
            const btn = document.getElementById('invoicePayBtn');
            if (btn) {
                btn.addEventListener('click', function() {
                    openPaymentModal(year, month, parseFloat(inv.total_usd));
                });
            }
        })
        .catch(() => {
            document.getElementById('currentInvoiceBody').innerHTML =
                '<p class="text-danger text-center mb-0">Could not load invoice.</p>';
            document.getElementById('breakdownBody').innerHTML =
                '<p class="text-danger text-center mb-0">Could not load the cost breakdown.</p>';
        });
}

// ---- Cost breakdown + estimate ----
// Rates of the monitor package; used only for the estimate, not for real invoices.
const SIM_ACTIVITY_USD        = 0.0002;
const SIM_SERVER_USD_PER_HOUR = 0.40;
let simBase = null;

function money(usd) {
    return '₹' + (parseFloat(usd || 0) * USD_TO_INR).toLocaleString('en-IN', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
}
function moneyG(usd) { return money(parseFloat(usd || 0) * 1.18); }
function count(n) { return Math.round(n).toLocaleString('en-IN'); }

function renderBreakdown(inv, year, month) {
    const base   = parseFloat(inv.base_rent_usd || 0);
    const usage  = parseFloat(inv.overage_amount || 0);
    const r2     = parseFloat(inv.r2_overage_amount || 0);
    const redis  = parseFloat(inv.redis_amount || 0);
    const total  = parseFloat(inv.total_usd || 0);
    const reqs   = inv.request_count || 0;
    const free   = inv.free_quota || 0;
    const paid   = inv.overage_requests || 0;
    const hours  = (inv.total_time_ms || 0) / 3600000;
    const open   = inv.status === 'accumulating';

    const now        = new Date();
    const isCurrent  = year === now.getFullYear() && month === now.getMonth() + 1;
    const daysInMo   = new Date(year, month, 0).getDate();
    const daysSoFar  = isCurrent ? Math.max(now.getDate(), 1) : daysInMo;
    const perDay     = reqs / daysSoFar;
    const projected  = isCurrent ? perDay * daysInMo : reqs;

    const share = v => total > 0 ? (v / total * 100) : 0;

    const row = (item, hint, qty, amount) => `
        <tr>
            <td>${item}<span class="item-hint">${hint}</span></td>
            <td class="num">${qty}</td>
            <td class="num">${amount}</td>
        </tr>`;

    document.getElementById('breakdownPeriod').textContent =
        new Date(year, month - 1).toLocaleString('default', { month: 'long', year: 'numeric' });

    document.getElementById('breakdownBody').innerHTML = `
        <p class="mb-3">
            ${isCurrent ? 'So far this month' : 'This month'} you made <strong>${count(reqs)}</strong> requests
            (about ${count(perDay)} a day) and used <strong>${hours.toFixed(2)} hours</strong> of server time.
            The fixed rent is ${base > 0 ? Math.round(share(base)) : 0}% of the bill.
        </p>
        <div class="progress cost-bar mb-2" role="img" aria-label="Share of each charge in the total">
            <div class="progress-bar bg-primary" style="width:${share(base)}%"></div>
            <div class="progress-bar bg-info" style="width:${share(usage)}%"></div>
            <div class="progress-bar bg-warning" style="width:${share(r2)}%"></div>
            <div class="progress-bar bg-secondary" style="width:${share(redis)}%"></div>
        </div>
        <div class="cost-legend mb-3">
            <span><i class="bg-primary"></i>Rent</span>
            <span><i class="bg-info"></i>Requests and server time</span>
            <span><i class="bg-warning"></i>Files and images</span>
            <span><i class="bg-secondary"></i>Cache</span>
        </div>
        <div class="table-responsive">
        <table class="table table-sm cost-table mb-3" width="100%">
            <thead class="thead-light">
                <tr><th>Charge</th><th class="num">Used</th><th class="num">Amount</th></tr>
            </thead>
            <tbody>
                ${row('Rent', 'Fixed monthly charge for your database', '1 month', moneyG(base))}
                ${row('Requests and server time',
                      `First ${count(free)} requests are free. You pay for the rest, or for the server time used if that costs more.`,
                      `${count(paid)} paid of ${count(reqs)}<br><span class="text-muted small">${hours.toFixed(2)} server hours</span>`,
                      moneyG(usage))}
                ${row('Files and images', 'Storage and reads of uploaded files', r2 > 0 ? 'In use' : 'Not used', r2 > 0 ? moneyG(r2) : '—')}
                ${row('Cache', 'Fast temporary storage for repeated work', redis > 0 ? 'In use' : 'Not used', redis > 0 ? moneyG(redis) : '—')}
                <tr class="cost-total"><td>${open ? 'Total so far' : 'Total payable'}<span class="item-hint">All amounts include GST</span></td><td></td><td class="num">${moneyG(total)}</td></tr>
            </tbody>
        </table>
        </div>
        ${isCurrent ? `<p class="small text-muted mb-0">At this pace the month ends near ${count(projected)} requests.</p>` : ''}
    `;

    simBase = { base, r2, redis, free, hoursPerReq: reqs > 0 ? hours / reqs : 0.0001, current: reqs, projected };
    initSimulator();
}

function initSimulator() {
    const input   = document.getElementById('simRequests');
    const presets = document.getElementById('simPresets');
    const start   = Math.round(simBase.projected);

    const options = [['This month so far', simBase.current], ['Month end', simBase.projected]];
    [2, 5, 10].forEach(m => options.push([`${m}× month end`, simBase.projected * m]));

    presets.innerHTML = options.map(([label, value]) =>
        `<button type="button" class="btn btn-sm btn-outline-primary" data-value="${Math.round(value)}">${label}</button>`).join('');
    presets.querySelectorAll('button').forEach(b => b.addEventListener('click', () => {
        input.value = b.dataset.value;
        renderSimulation();
    }));

    input.disabled = false;
    input.value = start;
    renderSimulation();
}

function renderSimulation() {
    const n        = Math.max(parseInt(document.getElementById('simRequests').value, 10) || 0, 0);
    const byReq    = Math.max(n - simBase.free, 0) * SIM_ACTIVITY_USD;
    const byServer = n * simBase.hoursPerReq * SIM_SERVER_USD_PER_HOUR;
    const usage    = Math.max(byReq, byServer);
    const total    = simBase.base + usage + simBase.r2 + simBase.redis;

    const line = (label, value, strong) =>
        `<tr${strong ? ' class="font-weight-bold"' : ''}><td>${label}</td><td class="text-right">${value}</td></tr>`;

    document.querySelector('#simResult tbody').innerHTML =
        line('Rent', moneyG(simBase.base)) +
        line(`Requests (${count(Math.max(n - simBase.free, 0))} paid)`, moneyG(byReq)) +
        line(`Server time (${(n * simBase.hoursPerReq).toFixed(1)} hours)`, moneyG(byServer)) +
        line('Files, images and cache (as this month)', moneyG(simBase.r2 + simBase.redis)) +
        line('Estimated total (GST included)', moneyG(total), true) +
        line('Cost per 1,000 requests', n > 0 ? moneyG(total / n * 1000) : '—');

    document.getElementById('simNote').textContent =
        'The usage charge is the higher of the request charge and the server-time charge. This is an estimate, not an invoice.';
}

document.getElementById('simRequests').addEventListener('input', renderSimulation);

// ---- Invoice history ----
function loadInvoiceHistory() {
    const tbody = document.getElementById('invoiceTableBody');
    tbody.innerHTML = '<tr><td colspan="10" class="text-center text-muted py-3"><i class="fas fa-spinner fa-spin"></i> Loading...</td></tr>';

    fetch(`${PROXY_URL}?ep=invoices`)
        .then(r => r.json())
        .then(data => {
            if (!data.success || !data.invoices.length) {
                tbody.innerHTML = '<tr><td colspan="10" class="text-center text-muted py-3">No invoices yet.</td></tr>';
                return;
            }

            const nowYear  = new Date().getFullYear();
            const nowMonth = new Date().getMonth() + 1;

            tbody.innerHTML = data.invoices.map(inv => {
                const isCurrentMonth = inv.period.year === nowYear && inv.period.month === nowMonth;
                const period  = new Date(inv.period.year, inv.period.month - 1)
                    .toLocaleString('default', { month: 'long', year: 'numeric' });
                const bclass  = inv.status === 'paid' ? 'badge-paid' : (inv.status === 'unpaid' ? 'badge-unpaid' : 'badge-pending');
                const payBtn  = inv.status === 'paid'
                    ? `<span class="text-success"><i class="fas fa-check"></i> Paid</span>`
                    : isCurrentMonth
                        ? `<span class="text-muted small">In progress</span>`
                        : `<button class="btn btn-success btn-sm pay-btn"
                                data-year="${inv.period.year}" data-month="${inv.period.month}"
                                data-total="${inv.total_usd}">Pay</button>`;
                const r2Amt = parseFloat(inv.r2_overage_amount || 0);

                return `<tr>
                    <td>${period}</td>
                    <td>${inv.request_count.toLocaleString()}</td>
                    <td>₹${inr(inv.base_rent_usd)}</td>
                    <td>₹${inr(inv.overage_amount)}</td>
                    <td>${r2Amt > 0 ? '₹' + inr(r2Amt) : '<span class="text-muted small">—</span>'}</td>
                    <td>₹${inr(inv.total_usd)}</td>
                    <td>₹${gstAmount(inv.total_usd)}</td>
                    <td><strong>₹${inrWithGst(inv.total_usd)}</strong></td>
                    <td><span class="badge-status ${bclass}">${inv.status.toUpperCase()}</span></td>
                    <td>${payBtn}</td>
                </tr>`;
            }).join('');

            // Wire all pay buttons
            tbody.querySelectorAll('.pay-btn').forEach(btn => {
                btn.addEventListener('click', function() {
                    openPaymentModal(
                        parseInt(this.dataset.year),
                        parseInt(this.dataset.month),
                        parseFloat(this.dataset.total)
                    );
                });
            });
        })
        .catch(() => {
            tbody.innerHTML = '<tr><td colspan="10" class="text-center text-danger py-3">Failed to load invoices.</td></tr>';
        });
}

// ---- Payment modal ----
function openPaymentModal(year, month, totalUSD) {
    const totalINR  = parseFloat(totalUSD) * USD_TO_INR;
    const gstINR    = totalINR * 0.18;
    const payable   = (totalINR + gstINR).toFixed(2);
    const period    = new Date(year, month - 1)
        .toLocaleString('default', { month: 'long', year: 'numeric' });

    document.getElementById('payModalPeriod').textContent = period;
    document.getElementById('payBaseUSD').textContent     = '₹' + totalINR.toFixed(2);
    document.getElementById('payGST').textContent         = '₹' + gstINR.toFixed(2);
    document.getElementById('payTotal').textContent       = '₹' + payable;

    $('#paymentModal').modal('show');

    // Store for use in button handlers
    $('#paymentModal').data({ year, month });
}

// ---- Razorpay ----
document.addEventListener('click', function(e) {
    if (!e.target.closest('#payRazorpay')) return;

    const modal = document.getElementById('paymentModal');
    const { year, month } = $('#paymentModal').data();

    const fd = new FormData();
    fd.append('year', year);
    fd.append('month', month);

    fetch(BASE_URL + 'users/db_monitor_create_razorpay_order', { method: 'POST', body: fd })
        .then(r => r.json())
        .then(order => {
            if (order.error) { alert('Error: ' + order.error); return; }

            const rzp = new Razorpay({
                key:         order.key,
                amount:      order.amount,
                currency:    order.currency,
                order_id:    order.order_id,
                name:        'ARknox DB Monitor',
                description: 'Invoice ' + new Date(year, month-1).toLocaleString('default',{month:'long',year:'numeric'}),
                prefill:     { name: order.name, email: order.email, contact: order.phone },
                handler: function(response) {
                    fetch(BASE_URL + 'users/db_monitor_verify_razorpay', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({
                            razorpay_payment_id: response.razorpay_payment_id,
                            razorpay_order_id:   response.razorpay_order_id,
                            razorpay_signature:  response.razorpay_signature,
                            year, month
                        })
                    })
                    .then(r => r.json())
                    .then(res => {
                        $('#paymentModal').modal('hide');
                        if (res.success) {
                            Swal.fire('Payment Successful!', 'Invoice marked as paid.', 'success')
                                .then(() => loadAll());
                        } else {
                            Swal.fire('Error', res.error || 'Verification failed', 'error');
                        }
                    });
                },
                modal: { ondismiss: () => Swal.fire('Cancelled', 'Payment was cancelled.', 'info') }
            });
            rzp.open();
        })
        .catch(() => alert('Failed to create order.'));
});

// ---- Cashfree ----
document.addEventListener('click', function(e) {
    if (!e.target.closest('#payCashfree')) return;

    const { year, month } = $('#paymentModal').data();

    const fd = new FormData();
    fd.append('year', year);
    fd.append('month', month);

    fetch(BASE_URL + 'users/db_monitor_create_cashfree_order', { method: 'POST', body: fd })
        .then(r => r.json())
        .then(order => {
            if (order.error) { alert('Error: ' + order.error); return; }

            const cashfree = Cashfree({ mode: CF_MODE });
            cashfree.checkout({
                paymentSessionId: order.payment_session_id,
                returnUrl: BASE_URL + 'users/db_monitor_cashfree_return?order_id=' + order.order_id
                    + '&year=' + year + '&month=' + month,
            });
        })
        .catch(() => alert('Failed to create Cashfree order.'));
});

// ---- Load everything ----
function loadAll() {
    const { year, month } = getSelectedPeriod();
    loadHealth();
    loadUsage(year, month);
    loadCurrentInvoice(year, month);
    loadDailyChart();
    loadInvoiceHistory();
}

document.getElementById('monthPicker').addEventListener('change', function() {
    const { year, month } = getSelectedPeriod();
    loadUsage(year, month);
    loadCurrentInvoice(year, month);
});

document.getElementById('refreshBtn').addEventListener('click', loadAll);

loadAll();
</script>
<?php end_js(); ?>
<?php endif; // monitor_url JS block ?>
