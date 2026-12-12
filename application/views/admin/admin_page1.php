<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Admin-Only Page 1</title>
</head>
<body>
    <h1>Welcome to Admin-Only Page 1</h1>
    <p>This page is only accessible by administrators.</p>
    <a href="<?php echo base_url('admin/admin_page2'); ?>">Go to Admin Page 2</a> |
    <a href="<?php echo base_url('admin/dashboard'); ?>">Go to Admin Dashboard</a> |
    <a href="<?php echo base_url('login/logout'); ?>">Logout</a>
</body>
</html>
