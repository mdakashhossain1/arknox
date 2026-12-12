<?php
start_css();
?>
<style>
.probe-code { max-height: 340px; overflow: auto; background: #f8f9fc; border: 1px solid #e3e6f0; border-radius: 4px; padding: 12px; font-size: 0.78rem; margin: 0; }
.probe-steps { padding-left: 1.2rem; }
.probe-steps li { margin-bottom: 0.5rem; }
.cost-table td, .cost-table th { vertical-align: middle; font-variant-numeric: tabular-nums; }
.cost-table .item-hint { display: block; font-size: 0.78rem; color: #6c757d; font-weight: 400; }
.cost-table .num { text-align: right; white-space: nowrap; }
.cost-table tr.cost-total td { border-top: 2px solid #5a5c69; font-weight: 700; }
.sim-presets .btn { margin: 0 4px 6px 0; }
#dropZone { border: 2px dashed #b7b9cc; border-radius: 6px; padding: 28px 16px; text-align: center; cursor: pointer; }
#dropZone.drag { background: #eaecf4; border-color: #4e73df; }
</style>
<?php end_css(); ?>

<div class="mb-3">
    <h1 class="h3 mb-0 text-gray-800">Check hosting cost</h1>
    <p class="mb-0 text-muted small">Measure the real traffic of any PHP site, then see what it would cost to host it here</p>
</div>

<ul class="nav nav-tabs mb-3" role="tablist">
    <li class="nav-item"><a class="nav-link active" data-toggle="tab" href="#tabInstall" role="tab">1. Install the recorder</a></li>
    <li class="nav-item"><a class="nav-link" data-toggle="tab" href="#tabCheck" role="tab">2. Check the cost</a></li>
</ul>

<div class="tab-content">
    <div class="tab-pane fade show active" id="tabInstall" role="tabpanel">
        <div class="row">
            <div class="col-lg-5 mb-4">
                <div class="card shadow h-100">
                    <div class="card-header py-3"><h6 class="m-0 font-weight-bold text-primary">Put this on the site you want to measure</h6></div>
                    <div class="card-body">
                        <ol class="probe-steps">
                            <li>Download the file and upload it to the site's main folder.</li>
                            <li>Open it and change <code>CHANGE-ME</code> to a secret of your own.</li>
                            <li>Add this line at the very top of the site's <code>index.php</code>:<br>
                                <code>require_once __DIR__ . '/arknox-probe.php';</code></li>
                            <li>Leave it running for at least 7 days. More days give a better estimate.</li>
                        </ol>
                        <p class="small text-muted">
                            The recorder keeps its data in a folder on your own site. It stores no IP address and no cookies.
                            Nothing is sent to us. It works with any framework and with plain PHP, on PHP 7.0 or newer.
                        </p>
                        <a href="<?php echo base_url('users/cost_probe_download'); ?>" class="btn btn-primary btn-block">
                            <i class="fas fa-download mr-1"></i> Download arknox-probe.php
                        </a>
                    </div>
                </div>
            </div>
            <div class="col-lg-7 mb-4">
                <div class="card shadow h-100">
                    <div class="card-header py-3 d-flex justify-content-between align-items-center">
                        <h6 class="m-0 font-weight-bold text-primary">The code</h6>
                        <button type="button" class="btn btn-sm btn-outline-primary" id="copyProbe">Copy</button>
                    </div>
                    <div class="card-body">
                        <pre class="probe-code" id="probeCode"><?php echo htmlspecialchars($probe_code, ENT_QUOTES, 'UTF-8'); ?></pre>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <div class="tab-pane fade" id="tabCheck" role="tabpanel">
        <div class="row">
            <div class="col-lg-5 mb-4">
                <div class="card shadow h-100">
                    <div class="card-header py-3"><h6 class="m-0 font-weight-bold text-primary">Upload the recorded data</h6></div>
                    <div class="card-body">
                        <p class="small mb-2">Get the data from the measured site, either way:</p>
                        <ul class="small">
                            <li>Open <code>https://their-site.com/?arknox_probe=export&amp;days=31&amp;key=THEIR_SECRET</code> and save the file it gives you.</li>
                            <li>Or copy the <code>.log</code> files from the <code>arknox-probe-data</code> folder.</li>
                        </ul>
                        <label id="dropZone" for="probeFiles" class="d-block mb-2">
                            <i class="fas fa-file-upload fa-2x text-gray-300 d-block mb-2"></i>
                            <span id="dropText">Choose files or drop them here</span>
                        </label>
                        <input type="file" id="probeFiles" class="d-none" multiple>
                        <p class="small text-muted mb-0">The files are read in your browser. They are not uploaded or stored on our server.</p>
                    </div>
                </div>
            </div>
            <div class="col-lg-7 mb-4">
                <div class="card shadow h-100">
                    <div class="card-header py-3 d-flex justify-content-between align-items-center">
                        <h6 class="m-0 font-weight-bold text-primary">What it would cost here</h6>
                        <select id="monthPick" class="form-control form-control-sm d-none" style="width:auto;"></select>
                    </div>
                    <div class="card-body" id="resultBody">
                        <p class="text-muted mb-0">Upload the data to see the monthly cost.</p>
                    </div>
                </div>
            </div>
        </div>

        <div class="card shadow mb-4 d-none" id="simCard">
            <div class="card-header py-3"><h6 class="m-0 font-weight-bold text-primary">If the traffic grows</h6></div>
            <div class="card-body">
                <div class="row">
                    <div class="col-lg-4 mb-3">
                        <label for="simN" class="small font-weight-bold mb-1">Activities per month</label>
                        <input type="number" min="0" step="1000" id="simN" class="form-control mb-2">
                        <div class="sim-presets" id="simPresets"></div>
                    </div>
                    <div class="col-lg-8">
                        <table class="table table-sm cost-table mb-0" width="100%"><tbody id="simRows"></tbody></table>
                    </div>
                </div>
            </div>
        </div>
    </div>
</div>

<?php start_js(); ?>
<script>
const USD_TO_INR = <?php echo json_encode((float) $usd_to_inr); ?>;
const RATES = { base: 7.00, free: 500, perActivity: 0.0002, perServerHour: 0.40 };
const WINDOW_SECONDS = 300;
const BLOCKED = [403, 404, 429];

let months = {};
let current = null;

const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const money = usd => '₹' + (usd * USD_TO_INR * 1.18).toLocaleString('en-IN', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const count = n => Math.round(n).toLocaleString('en-IN');

function parseLines(text) {
    const seen = new Set();
    const rows = [];
    text.split('\n').forEach(line => {
        if (!line || line[0] === '#' || seen.has(line)) return;
        seen.add(line);
        const p = line.split('\t');
        if (p.length < 7) return;
        const ts = parseInt(p[0], 10);
        if (!ts) return;
        rows.push({ ts, visitor: p[1], method: p[2], route: p[3], status: parseInt(p[4], 10), ms: parseInt(p[5], 10) || 0, bot: p[6].trim() === '1' });
    });
    return rows;
}

function groupByMonth(rows) {
    const out = {};
    rows.forEach(r => {
        const d = new Date(r.ts * 1000);
        const key = d.getUTCFullYear() + '-' + String(d.getUTCMonth() + 1).padStart(2, '0');
        (out[key] = out[key] || []).push(r);
    });
    return out;
}

function analyse(key, rows) {
    rows.sort((a, b) => a.ts - b.ts);
    let bots = 0, blocked = 0, repeats = 0, activities = 0, ms = 0;
    const started = new Map();
    const routes = new Map();

    rows.forEach(r => {
        ms += r.ms;
        if (r.bot) { bots++; return; }
        if (BLOCKED.includes(r.status)) { blocked++; return; }
        const k = r.visitor + '|' + r.method + '|' + r.route;
        const t = started.get(k);
        if (t === undefined || r.ts - t >= WINDOW_SECONDS) {
            started.set(k, r.ts);
            activities++;
            routes.set(r.route, (routes.get(r.route) || 0) + 1);
        } else {
            repeats++;
        }
    });

    const [y, m] = key.split('-').map(Number);
    const monthDays = new Date(y, m, 0).getDate();
    const span = (rows[rows.length - 1].ts - rows[0].ts) / 86400;
    const daysCovered = Math.min(Math.max(Math.ceil(span), 1), monthDays);

    return {
        key, hits: rows.length, bots, blocked, repeats, activities, ms, monthDays, daysCovered,
        factor: monthDays / daysCovered,
        first: new Date(rows[0].ts * 1000), last: new Date(rows[rows.length - 1].ts * 1000),
        topRoutes: [...routes.entries()].sort((a, b) => b[1] - a[1]).slice(0, 6),
    };
}

function bill(activities, hours) {
    const byRequests = Math.max(activities - RATES.free, 0) * RATES.perActivity;
    const byServer = hours * RATES.perServerHour;
    const usage = Math.max(byRequests, byServer);
    return { byRequests, byServer, usage, total: RATES.base + usage };
}

function render(a) {
    current = a;
    const est = { activities: Math.round(a.activities * a.factor), hours: a.ms / 3600000 * a.factor };
    const b = bill(est.activities, est.hours);
    const fmtDate = d => d.toLocaleDateString('en-IN', { day: 'numeric', month: 'short', timeZone: 'UTC' });
    const partial = a.factor > 1.01;

    document.getElementById('resultBody').innerHTML = `
        <p class="mb-3">
            The data covers <strong>${a.daysCovered} day${a.daysCovered > 1 ? 's' : ''}</strong> (${fmtDate(a.first)} to ${fmtDate(a.last)}).
            It holds <strong>${count(a.hits)}</strong> requests, of which <strong>${count(a.activities)}</strong> are real visits that count.
            ${partial ? `For a full month of ${a.monthDays} days that is about <strong>${count(est.activities)}</strong> visits.` : ''}
        </p>
        <div class="table-responsive">
        <table class="table table-sm cost-table mb-3" width="100%">
            <thead class="thead-light"><tr><th>What happened to the requests</th><th class="num">Requests</th></tr></thead>
            <tbody>
                <tr><td>Recorded in total</td><td class="num">${count(a.hits)}</td></tr>
                <tr><td>Bots and crawlers, not charged</td><td class="num">− ${count(a.bots)}</td></tr>
                <tr><td>Blocked, missing or scanner hits, not charged</td><td class="num">− ${count(a.blocked)}</td></tr>
                <tr><td>Same visitor on the same page within 5 minutes, counted once</td><td class="num">− ${count(a.repeats)}</td></tr>
                <tr class="cost-total"><td>Visits that count</td><td class="num">${count(a.activities)}</td></tr>
            </tbody>
        </table>
        </div>
        <div class="table-responsive">
        <table class="table table-sm cost-table mb-2" width="100%">
            <thead class="thead-light"><tr><th>Monthly charge</th><th class="num">Used</th><th class="num">Amount</th></tr></thead>
            <tbody>
                <tr><td>Rent<span class="item-hint">Fixed monthly charge</span></td><td class="num">1 month</td><td class="num">${money(RATES.base)}</td></tr>
                <tr><td>Visits and server time
                    <span class="item-hint">First ${count(RATES.free)} visits are free. You pay for the rest, or for the server time used if that costs more.</span></td>
                    <td class="num">${count(Math.max(est.activities - RATES.free, 0))} paid<br><span class="text-muted small">${est.hours.toFixed(2)} server hours</span></td>
                    <td class="num">${money(b.usage)}</td></tr>
                <tr class="cost-total"><td>Total per month<span class="item-hint">All amounts include GST</span></td><td></td><td class="num">${money(b.total)}</td></tr>
            </tbody>
        </table>
        </div>
        <p class="small text-muted mb-2">Files, images and cache are not measured here. They are billed by use, and add to this total only if the site uses them.</p>
        ${a.topRoutes.length ? `<p class="small mb-1 font-weight-bold">Busiest pages</p>
        <p class="small mb-0">${a.topRoutes.map(([r, n]) => `<code>${esc(r)}</code> ${count(n)}`).join(' &nbsp;·&nbsp; ')}</p>` : ''}
    `;

    initSimulator(est);
}

function initSimulator(est) {
    document.getElementById('simCard').classList.remove('d-none');
    const input = document.getElementById('simN');
    const presets = document.getElementById('simPresets');
    const hoursPerActivity = est.activities > 0 ? est.hours / est.activities : 0.0001;

    presets.innerHTML = [['As measured', 1], ['2×', 2], ['5×', 5], ['10×', 10]]
        .map(([label, m]) => `<button type="button" class="btn btn-sm btn-outline-primary" data-n="${Math.round(est.activities * m)}">${label}</button>`).join('');
    presets.querySelectorAll('button').forEach(btn => btn.addEventListener('click', () => { input.value = btn.dataset.n; renderSim(hoursPerActivity); }));
    input.oninput = () => renderSim(hoursPerActivity);
    input.value = Math.round(est.activities);
    renderSim(hoursPerActivity);
}

function renderSim(hoursPerActivity) {
    const n = Math.max(parseInt(document.getElementById('simN').value, 10) || 0, 0);
    const b = bill(n, n * hoursPerActivity);
    const row = (label, value, strong) => `<tr${strong ? ' class="cost-total"' : ''}><td>${label}</td><td class="num">${value}</td></tr>`;
    document.getElementById('simRows').innerHTML =
        row('Rent', money(RATES.base)) +
        row(`Visits (${count(Math.max(n - RATES.free, 0))} paid)`, money(b.byRequests)) +
        row(`Server time (${(n * hoursPerActivity).toFixed(1)} hours)`, money(b.byServer)) +
        row('Total per month (GST included)', money(b.total), true) +
        row('Cost per 1,000 visits', n > 0 ? money(b.total / n * 1000) : '—');
}

async function handleFiles(files) {
    const body = document.getElementById('resultBody');
    if (!files.length) return;
    document.getElementById('dropText').textContent = files.length + ' file' + (files.length > 1 ? 's' : '') + ' selected';
    body.innerHTML = '<p class="text-muted mb-0"><i class="fas fa-spinner fa-spin"></i> Reading...</p>';

    const texts = await Promise.all([...files].map(f => f.text()));
    const rows = parseLines(texts.join('\n'));
    if (!rows.length) {
        body.innerHTML = '<p class="text-danger mb-0">No recorded requests found in these files. Use the file from the export address or the .log files from the data folder.</p>';
        return;
    }

    months = groupByMonth(rows);
    const keys = Object.keys(months).sort();
    const pick = document.getElementById('monthPick');
    pick.innerHTML = keys.map(k => `<option value="${k}">${new Date(k + '-01T00:00:00Z').toLocaleString('default', { month: 'long', year: 'numeric', timeZone: 'UTC' })}</option>`).join('');
    pick.value = keys[keys.length - 1];
    pick.classList.toggle('d-none', keys.length < 2);
    render(analyse(pick.value, months[pick.value]));
}

const fileInput = document.getElementById('probeFiles');
const dropZone = document.getElementById('dropZone');
fileInput.addEventListener('change', () => handleFiles(fileInput.files));
document.getElementById('monthPick').addEventListener('change', e => render(analyse(e.target.value, months[e.target.value])));
['dragenter', 'dragover'].forEach(t => dropZone.addEventListener(t, e => { e.preventDefault(); dropZone.classList.add('drag'); }));
['dragleave', 'drop'].forEach(t => dropZone.addEventListener(t, e => { e.preventDefault(); dropZone.classList.remove('drag'); }));
dropZone.addEventListener('drop', e => handleFiles(e.dataTransfer.files));

document.getElementById('copyProbe').addEventListener('click', function () {
    navigator.clipboard.writeText(document.getElementById('probeCode').textContent).then(() => {
        this.textContent = 'Copied';
        setTimeout(() => { this.textContent = 'Copy'; }, 1500);
    });
});
</script>
<?php end_js(); ?>
