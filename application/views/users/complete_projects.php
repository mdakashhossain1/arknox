<h1 class="h3 mb-2 text-gray-800">Completed Projects</h1>
<p class="mb-4">List of your successful projects.</p>

<!-- DataTable to Display Records -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 font-weight-bold text-primary">Completed Projects</h6>
    </div>
    <div class="card-body">
        <div class="table-responsive">
            <table id="projectsTable" class="table table-bordered" width="100%" cellspacing="0">
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Project Name</th>
                        <th>Start Date</th>
                        <th>End Date</th>
                        <th>Status</th>
                        <th>Price</th>
                        <th>Payment mode</th>
                        <th>Invoice</th>
                    </tr>
                </thead>
                <tbody>
                    <?php if (!empty($projects)): ?>
                        <?php foreach ($projects as $project): ?>
                            <tr>
                                <td><?php echo $project['id']; ?></td>
                                <td><?php echo $project['project_name']; ?></td>
                                <td><?php echo $project['project_start_date']; ?></td>
                                <td><?php echo $project['project_end_date']; ?></td>
                                <td><?php echo $project['project_status']; ?></td>
                                <td><?php echo $project['project_price']; ?></td>
                                <td><?php echo $project['mode_of_payment']; ?></td>
                                <td>
                                    <a href="<?php echo site_url('Users/view_invoice/' . $project['id']); ?>"
                                        class="btn btn-primary btn-sm">
                                        View Invoice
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

<?php
start_js();
?>
<script>
$(document).ready(function() {
    $('#projectsTable').DataTable({
        "pageLength": 10,
        "ordering": true,
        "searching": true
    });
});
</script>
<?php
end_js();
?>
