<!-- favicon -->
<link rel="shortcut icon" href="<?php echo base_url('assets/images/favicon/favicon.ico'); ?>" type="image/x-icon">
<link rel="icon" href="<?php echo base_url('assets/images/favicon/favicon.ico'); ?>" type="image/x-icon">
<link rel="apple-touch-icon" sizes="57x57" href="<?php echo base_url('assets/images/favicon/apple-icon-57x57.png'); ?>">
<link rel="apple-touch-icon" sizes="60x60" href="<?php echo base_url('assets/images/favicon/apple-icon-60x60.png'); ?>">
<link rel="apple-touch-icon" sizes="72x72" href="<?php echo base_url('assets/images/favicon/apple-icon-72x72.png'); ?>">
<link rel="apple-touch-icon" sizes="76x76" href="<?php echo base_url('assets/images/favicon/apple-icon-76x76.png'); ?>">
<link rel="apple-touch-icon" sizes="114x114" href="<?php echo base_url('assets/images/favicon/apple-icon-114x114.png'); ?>">
<link rel="apple-touch-icon" sizes="120x120" href="<?php echo base_url('assets/images/favicon/apple-icon-120x120.png'); ?>">
<link rel="apple-touch-icon" sizes="144x144" href="<?php echo base_url('assets/images/favicon/apple-icon-144x144.png'); ?>">
<link rel="apple-touch-icon" sizes="152x152" href="<?php echo base_url('assets/images/favicon/apple-icon-152x152.png'); ?>">
<link rel="apple-touch-icon" sizes="180x180" href="<?php echo base_url('assets/images/favicon/apple-icon-180x180.png'); ?>">
<link rel="icon" type="image/png" sizes="192x192" href="<?php echo base_url('assets/images/favicon/android-icon-192x192.png'); ?>">
<link rel="icon" type="image/png" sizes="32x32" href="<?php echo base_url('assets/images/favicon/favicon-32x32.png'); ?>">
<link rel="icon" type="image/png" sizes="96x96" href="<?php echo base_url('assets/images/favicon/favicon-96x96.png'); ?>">
<link rel="icon" type="image/png" sizes="16x16" href="<?php echo base_url('assets/images/favicon/favicon-16x16.png'); ?>">
<link rel="manifest" href="<?php echo base_url('assets/images/favicon/manifest.json'); ?>">
<meta name="msapplication-config" content="<?php echo base_url('assets/images/favicon/browserconfig.xml'); ?>">
<meta name="msapplication-TileColor" content="#F25C05">
<meta name="msapplication-TileImage" content="<?php echo base_url('assets/images/favicon/ms-icon-144x144.png'); ?>">
<meta name="theme-color" content="#F25C05">

<!-- INSTANT Sidebar State - Runs BEFORE page renders to prevent flicker -->
<script>
(function() {
    var sidebarState = localStorage.getItem('sidebarState');
    var windowWidth = window.innerWidth || document.documentElement.clientWidth;

    // Determine if sidebar should be toggled (hidden)
    var shouldToggle = false;

    if (windowWidth < 768) {
        // Mobile: Hide by default unless user explicitly opened it
        shouldToggle = (sidebarState === null || sidebarState === 'toggled');
    } else {
        // Desktop: Show by default unless user explicitly collapsed it
        shouldToggle = (sidebarState === 'toggled');
    }

    // Apply classes IMMEDIATELY before body renders
    if (shouldToggle) {
        document.documentElement.className += ' sidebar-toggled-instant';
    }
})();
</script>

<!-- Critical CSS to hide sidebar instantly (before body loads) -->
<style>
html.sidebar-toggled-instant body {
    overflow-x: hidden;
}
html.sidebar-toggled-instant .sidebar {
    margin-left: -14rem;
}
@media (min-width: 768px) {
    html.sidebar-toggled-instant .sidebar {
        margin-left: -6.5rem;
    }
}
</style>

<script src="https://cdnjs.cloudflare.com/ajax/libs/moment.js/2.29.1/moment.min.js"></script>
