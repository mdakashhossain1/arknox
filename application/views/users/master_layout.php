<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <title><?php echo isset($title) ? $title : 'User Panel'; ?></title>

    <!-- Favicon -->
    <link rel="shortcut icon" href="<?php echo base_url('assets/images/favicon/favicon.ico'); ?>" type="image/x-icon">
    <link rel="icon" href="<?php echo base_url('assets/images/favicon/favicon.ico'); ?>" type="image/x-icon">
    <link rel="apple-touch-icon" sizes="180x180" href="<?php echo base_url('assets/images/favicon/apple-icon-180x180.png'); ?>">
    <link rel="icon" type="image/png" sizes="32x32" href="<?php echo base_url('assets/images/favicon/favicon-32x32.png'); ?>">
    <meta name="msapplication-TileColor" content="#F25C05">
    <meta name="theme-color" content="#F25C05">

    <!-- Bootstrap 5 CSS CDN -->
    <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.3.0/dist/css/bootstrap.min.css" rel="stylesheet">

    <!-- Font Awesome CDN -->
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css">

    <!-- DataTables CSS CDN -->
    <link rel="stylesheet" href="https://cdn.datatables.net/1.13.6/css/dataTables.bootstrap5.min.css">

    <!-- Chart.js CDN (for dashboard) -->
    <script src="https://cdn.jsdelivr.net/npm/chart.js@4.4.0/dist/chart.umd.min.js"></script>

    <!-- Moment.js CDN -->
    <script src="https://cdnjs.cloudflare.com/ajax/libs/moment.js/2.29.4/moment.min.js"></script>

    <!-- SweetAlert2 CDN -->
    <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>

    <!-- Custom Styles -->
    <style>
        /* Dark Mode Variables */
        :root {
            --bg-primary: #ffffff;
            --bg-secondary: #f8f9fc;
            --bg-sidebar: linear-gradient(180deg, #ffffff 0%, #fafafa 100%);
            --bg-topnav: linear-gradient(135deg, #ffffff 0%, #fafafa 100%);
            --text-primary: #495057;
            --text-secondary: #6c757d;
            --text-muted: #858796;
            --border-color: #dee2e6;
            --border-light: #e3e6f0;
            --card-bg: #ffffff;
            --input-bg: #ffffff;
            --hover-bg: #f8f9fa;
            --shadow: rgba(0, 0, 0, 0.08);
        }

        body.dark-mode {
            --bg-primary: #1a1d23;
            --bg-secondary: #0f1115;
            --bg-sidebar: linear-gradient(180deg, #1a1d23 0%, #14161b 100%);
            --bg-topnav: linear-gradient(135deg, #1a1d23 0%, #14161b 100%);
            --text-primary: #e4e6eb;
            --text-secondary: #b0b3b8;
            --text-muted: #8a8d91;
            --border-color: #3a3b3c;
            --border-light: #2d2f33;
            --card-bg: #242629;
            --input-bg: #2d2f33;
            --hover-bg: #2d2f33;
            --shadow: rgba(0, 0, 0, 0.3);
        }

        body {
            background: var(--bg-secondary);
            color: var(--text-primary);
            transition: background 0.3s ease, color 0.3s ease;
        }

        /* Sidebar Styles */
        .sidebar-bootstrap {
            position: fixed;
            top: 0;
            left: 0;
            width: 260px;
            height: 100vh;
            overflow-y: auto;
            background: var(--bg-sidebar);
            border-right: 1px solid var(--border-color);
            z-index: 1000;
            box-shadow: 4px 0 20px var(--shadow);
            padding: 0 0.5rem;
        }

        .sidebar-bootstrap .sidebar-brand {
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 1.5rem 1rem;
            background: linear-gradient(135deg, #F25C05 0%, #ff7b3d 50%, #d94f04 100%);
            color: white;
            font-weight: 700;
            font-size: 1.1rem;
            margin: 0 -0.5rem 1rem -0.5rem;
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.3);
            position: relative;
            overflow: hidden;
        }

        .sidebar-bootstrap .sidebar-brand::before {
            content: '';
            position: absolute;
            top: -50%;
            left: -50%;
            width: 200%;
            height: 200%;
            background: linear-gradient(45deg, transparent, rgba(255,255,255,0.1), transparent);
            transform: rotate(45deg);
            animation: shine 3s infinite;
        }

        @keyframes shine {
            0% { transform: translateX(-100%) translateY(-100%) rotate(45deg); }
            100% { transform: translateX(100%) translateY(100%) rotate(45deg); }
        }

        .sidebar-bootstrap .sidebar-brand-icon {
            font-size: 2rem;
            margin-right: 0.5rem;
            filter: drop-shadow(0 2px 4px rgba(0,0,0,0.2));
        }

        .sidebar-bootstrap .sidebar-brand-text {
            position: relative;
            z-index: 1;
        }

        .sidebar-bootstrap .sidebar-heading {
            padding: 0.75rem 1rem;
            font-size: 0.7rem;
            font-weight: 800;
            text-transform: uppercase;
            color: #F25C05;
            letter-spacing: 1px;
            margin-top: 0.5rem;
            position: relative;
            display: flex;
            align-items: center;
        }

        .sidebar-bootstrap .sidebar-heading::before {
            content: '';
            width: 3px;
            height: 14px;
            background: linear-gradient(180deg, #F25C05 0%, #ff7b3d 100%);
            margin-right: 8px;
            border-radius: 2px;
        }

        .sidebar-bootstrap .sidebar-divider {
            border: 0;
            height: 1px;
            background: linear-gradient(90deg, transparent 0%, var(--border-light) 50%, transparent 100%);
            margin: 0.75rem 1rem;
        }

        .sidebar-bootstrap .sidebar-version {
            position: sticky;
            bottom: 0;
            left: 0;
            right: 0;
            padding: 1rem;
            margin: 0 -0.5rem;
            background: linear-gradient(180deg, transparent 0%, var(--hover-bg) 20%, var(--card-bg) 100%);
            border-top: 1px solid var(--border-light);
            text-align: center;
        }

        .sidebar-bootstrap .sidebar-version-badge {
            display: inline-flex;
            align-items: center;
            justify-content: center;
            padding: 0.5rem 1rem;
            background: linear-gradient(135deg, #F25C05 0%, #ff7b3d 100%);
            color: white;
            font-size: 0.75rem;
            font-weight: 700;
            border-radius: 20px;
            box-shadow: 0 4px 10px rgba(242, 92, 5, 0.3);
            letter-spacing: 0.5px;
        }

        .sidebar-bootstrap .sidebar-version-badge i {
            margin-right: 0.5rem;
            font-size: 0.9rem;
        }

        .sidebar-bootstrap .nav-link {
            color: var(--text-secondary);
            padding: 0.75rem 1rem;
            border-left: 3px solid transparent;
            border-radius: 8px;
            transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
            display: flex;
            align-items: center;
            text-decoration: none;
            position: relative;
            margin: 2px 0;
        }

        .sidebar-bootstrap .nav-link::before {
            content: '';
            position: absolute;
            left: 0;
            top: 0;
            height: 100%;
            width: 0;
            background: linear-gradient(90deg, rgba(242, 92, 5, 0.1) 0%, transparent 100%);
            transition: width 0.3s ease;
        }

        .sidebar-bootstrap .nav-link:hover {
            background-color: var(--hover-bg);
            color: #F25C05;
            border-left-color: #F25C05;
            transform: translateX(5px);
            box-shadow: 0 2px 8px rgba(242, 92, 5, 0.1);
        }

        .sidebar-bootstrap .nav-link:hover::before {
            width: 100%;
        }

        .sidebar-bootstrap .nav-link.active {
            background: linear-gradient(90deg, #fff3e6 0%, #ffffff 100%);
            color: #F25C05;
            border-left-color: #F25C05;
            font-weight: 600;
            box-shadow: 0 2px 12px rgba(242, 92, 5, 0.15);
        }

        .sidebar-bootstrap .nav-link i {
            width: 35px;
            height: 35px;
            margin-right: 0.75rem;
            text-align: center;
            display: flex;
            align-items: center;
            justify-content: center;
            background: var(--hover-bg);
            border-radius: 8px;
            transition: all 0.3s ease;
        }

        .sidebar-bootstrap .nav-link:hover i {
            background: linear-gradient(135deg, #F25C05 0%, #ff7b3d 100%);
            color: white;
            transform: rotate(5deg) scale(1.1);
        }

        .sidebar-bootstrap .nav-link.active i {
            background: linear-gradient(135deg, #F25C05 0%, #ff7b3d 100%);
            color: white;
            box-shadow: 0 4px 8px rgba(242, 92, 5, 0.3);
        }

        .sidebar-bootstrap .nav-link .ms-auto {
            margin-left: auto;
            transition: transform 0.2s;
        }

        .sidebar-bootstrap .nav-link[aria-expanded="true"] .ms-auto {
            transform: rotate(180deg);
        }

        .sidebar-bootstrap .sidebar-collapse {
            background: var(--hover-bg);
            border-left: 3px solid var(--border-color);
            margin-left: 1rem;
        }

        .sidebar-bootstrap .sidebar-collapse .sidebar-collapse-header {
            padding: 0.5rem 1rem;
            font-size: 0.7rem;
            font-weight: 600;
            color: var(--text-muted);
            text-transform: uppercase;
            background: var(--card-bg);
        }

        .sidebar-bootstrap .sidebar-collapse .nav-link {
            padding: 0.5rem 1rem;
            font-size: 0.9rem;
            border-left: none;
            padding-left: 2rem;
        }

        .sidebar-bootstrap .sidebar-collapse .nav-link:hover {
            background: var(--card-bg);
            padding-left: 2.25rem;
        }

        .sidebar-bootstrap .sidebar-collapse .nav-link.active {
            background: #fff3e6;
            color: #F25C05;
            font-weight: 500;
        }

        /* Hide Sidebar Scrollbar */
        .sidebar-bootstrap::-webkit-scrollbar {
            display: none;
        }

        .sidebar-bootstrap {
            -ms-overflow-style: none;  /* IE and Edge */
            scrollbar-width: none;  /* Firefox */
        }

        /* Topnav Styles */
        .topnav-bootstrap {
            position: fixed;
            top: 0;
            left: 260px;
            right: 0;
            height: 75px;
            background: var(--bg-topnav);
            border-bottom: 1px solid var(--border-light);
            box-shadow: 0 4px 20px var(--shadow);
            z-index: 999;
            display: flex;
            align-items: center;
            padding: 0 2rem;
            transition: all 0.3s ease;
            backdrop-filter: blur(10px);
        }

        .main-content {
            margin-left: 260px;
            margin-top: 75px;
            padding: 1.5rem;
            min-height: calc(100vh - 75px);
            background: var(--bg-secondary);
            transition: all 0.3s ease;
        }

        .topnav-search-form {
            flex: 1;
            max-width: 500px;
        }

        .topnav-search-input {
            border-radius: 30px;
            border: 2px solid var(--border-light);
            padding: 0.65rem 1.25rem;
            font-size: 0.9rem;
            background: var(--input-bg);
            color: var(--text-primary);
            transition: all 0.3s ease;
        }

        .topnav-search-input:focus {
            border-color: #F25C05;
            box-shadow: 0 0 0 0.3rem rgba(242, 92, 5, 0.12);
            outline: none;
            transform: translateY(-1px);
        }

        .topnav-search-input::placeholder {
            color: #adb5bd;
        }

        .topnav-search-btn {
            border-radius: 30px;
            background: linear-gradient(135deg, #F25C05 0%, #ff7b3d 100%);
            border: none;
            color: white;
            padding: 0.65rem 1.75rem;
            transition: all 0.3s ease;
            font-weight: 600;
            box-shadow: 0 4px 12px rgba(242, 92, 5, 0.25);
        }

        .topnav-search-btn:hover {
            background: linear-gradient(135deg, #d94f04 0%, #F25C05 100%);
            transform: translateY(-2px);
            box-shadow: 0 6px 20px rgba(242, 92, 5, 0.35);
        }

        .topnav-search-btn i {
            margin-right: 0.25rem;
        }

        .topnav-nav {
            display: flex;
            align-items: center;
            gap: 1rem;
            margin-left: auto;
        }

        .topnav-dropdown {
            position: relative;
        }

        .topnav-icon-btn {
            position: relative;
            background: var(--hover-bg);
            border: none;
            color: var(--text-secondary);
            font-size: 1.2rem;
            padding: 0.65rem;
            cursor: pointer;
            transition: all 0.3s ease;
            border-radius: 12px;
            width: 45px;
            height: 45px;
            display: flex;
            align-items: center;
            justify-content: center;
        }

        .topnav-icon-btn:hover {
            color: #F25C05;
            background: linear-gradient(135deg, #fff3e6 0%, #ffe8d5 100%);
            transform: translateY(-2px) scale(1.05);
            box-shadow: 0 4px 12px rgba(242, 92, 5, 0.15);
        }

        .topnav-badge {
            position: absolute;
            top: -5px;
            right: -5px;
            background: linear-gradient(135deg, #e74a3b 0%, #ff6b5b 100%);
            color: white;
            font-size: 0.7rem;
            font-weight: 700;
            padding: 0.2rem 0.4rem;
            border-radius: 50%;
            min-width: 18px;
            min-height: 18px;
            text-align: center;
            box-shadow: 0 0 6px rgba(231, 74, 59, 0.5);
            display: flex;
            align-items: center;
            justify-content: center;
        }

        .topnav-user-btn {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            background: transparent;
            border: none;
            cursor: pointer;
            padding: 0.4rem 0.6rem 0.4rem 0.4rem;
            border-radius: 30px;
            transition: all 0.3s ease;
        }

        .topnav-user-btn:hover {
            background: var(--hover-bg);
            transform: translateY(-2px);
            box-shadow: 0 4px 15px rgba(242, 92, 5, 0.2);
        }

        .topnav-user-name {
            color: var(--text-primary);
            font-size: 0.9rem;
            font-weight: 600;
            padding-right: 0.5rem;
        }

        .topnav-user-img {
            width: 42px;
            height: 42px;
            border-radius: 50%;
            border: 3px solid #F25C05;
            box-shadow: 0 2px 8px rgba(242, 92, 5, 0.3);
            transition: all 0.3s ease;
        }

        .topnav-user-btn:hover .topnav-user-img {
            transform: scale(1.08);
            box-shadow: 0 4px 12px rgba(242, 92, 5, 0.4);
        }

        .topnav-dropdown-menu {
            position: absolute;
            top: calc(100% + 10px);
            right: 0;
            margin-top: 0.5rem;
            background: var(--card-bg);
            border-radius: 15px;
            box-shadow: 0 10px 40px var(--shadow);
            min-width: 280px;
            display: none;
            z-index: 1000;
            border: 1px solid var(--border-light);
            overflow: hidden;
            animation: slideDown 0.3s ease;
        }

        @keyframes slideDown {
            from {
                opacity: 0;
                transform: translateY(-10px);
            }
            to {
                opacity: 1;
                transform: translateY(0);
            }
        }

        .topnav-dropdown-menu.show {
            display: block;
        }

        .topnav-dropdown-header {
            padding: 1rem 1.25rem;
            border-bottom: 2px solid var(--hover-bg);
            font-size: 0.85rem;
            font-weight: 700;
            color: var(--text-primary);
            text-transform: uppercase;
            letter-spacing: 0.5px;
            background: var(--hover-bg);
        }

        .topnav-dropdown-item {
            display: flex;
            align-items: center;
            gap: 0.85rem;
            padding: 0.85rem 1.25rem;
            color: var(--text-secondary);
            text-decoration: none;
            transition: all 0.3s ease;
            position: relative;
        }

        .topnav-dropdown-item::before {
            content: '';
            position: absolute;
            left: 0;
            top: 0;
            height: 100%;
            width: 3px;
            background: #F25C05;
            transform: scaleY(0);
            transition: transform 0.3s ease;
        }

        .topnav-dropdown-item:hover {
            background: linear-gradient(90deg, #fff3e6 0%, #ffffff 100%);
            color: #F25C05;
            padding-left: 1.5rem;
        }

        .topnav-dropdown-item:hover::before {
            transform: scaleY(1);
        }

        .topnav-dropdown-item i {
            width: 20px;
            text-align: center;
            font-size: 1rem;
        }

        .topnav-divider {
            height: 1px;
            background: var(--border-light);
            margin: 0.5rem 0;
        }

        .topnav-message-item {
            display: flex;
            gap: 0.75rem;
            padding: 0.75rem 1rem;
            border-bottom: 1px solid var(--border-light);
            text-decoration: none;
            transition: all 0.2s ease;
        }

        .topnav-message-item:hover {
            background: var(--hover-bg);
        }

        .topnav-message-img {
            width: 40px;
            height: 40px;
            border-radius: 50%;
        }

        .topnav-message-text {
            flex: 1;
        }

        .topnav-message-title {
            color: var(--text-primary);
            font-size: 0.9rem;
            font-weight: 600;
            margin-bottom: 0.25rem;
        }

        .topnav-message-time {
            color: var(--text-muted);
            font-size: 0.75rem;
        }

        .topnav-mobile-toggle {
            display: none;
            background: none;
            border: none;
            color: #5a5c69;
            font-size: 1.5rem;
            margin-right: 1rem;
            cursor: pointer;
            z-index: 1001;
            padding: 0.5rem;
        }

        .topnav-mobile-toggle:hover {
            color: #F25C05;
        }

        /* Mobile Responsive */
        @media (max-width: 768px) {
            .sidebar-bootstrap {
                transform: translateX(-100%);
                padding: 0;
            }

            .sidebar-bootstrap .sidebar-brand {
                margin: 0 0 1rem 0;
                border-radius: 0;
            }

            .sidebar-bootstrap .nav-link {
                border-radius: 0;
            }

            .sidebar-bootstrap .sidebar-version {
                margin: 0;
            }

            .sidebar-bootstrap.show {
                transform: translateX(0);
            }

            .topnav-bootstrap {
                left: 0;
            }

            .main-content {
                margin-left: 0;
            }

            .topnav-mobile-toggle {
                display: flex;
            }

            .topnav-search-form {
                display: none;
            }

            .topnav-user-name {
                display: none;
            }

            .topnav-clock {
                display: none !important;
            }
        }

        /* Footer Styles */
        .sticky-footer {
            background: var(--card-bg);
            padding: 1rem 0;
            border-top: 1px solid var(--border-light);
        }

        .copyright {
            color: var(--text-secondary);
            font-size: 0.875rem;
        }

        /* Dark Mode - Bootstrap Cards & Components */
        body.dark-mode .card {
            background: var(--card-bg);
            border-color: var(--border-color);
        }

        body.dark-mode .card-body {
            color: var(--text-primary);
        }

        body.dark-mode .card-header {
            background: var(--hover-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode .text-gray-800,
        body.dark-mode .h1, body.dark-mode .h2, body.dark-mode .h3,
        body.dark-mode .h4, body.dark-mode .h5, body.dark-mode .h6,
        body.dark-mode h1, body.dark-mode h2, body.dark-mode h3,
        body.dark-mode h4, body.dark-mode h5, body.dark-mode h6 {
            color: var(--text-primary) !important;
        }

        body.dark-mode .text-gray-600 {
            color: var(--text-secondary) !important;
        }

        body.dark-mode .text-gray-300,
        body.dark-mode .text-muted {
            color: var(--text-muted) !important;
        }

        body.dark-mode .bg-white {
            background: var(--card-bg) !important;
        }

        body.dark-mode .bg-light {
            background: var(--hover-bg) !important;
        }

        body.dark-mode .border {
            border-color: var(--border-color) !important;
        }

        /* Dark Mode - Tables */
        body.dark-mode .table {
            color: var(--text-primary);
            border-color: var(--border-color);
        }

        body.dark-mode .table thead th {
            background: var(--hover-bg);
            color: var(--text-primary);
            border-color: var(--border-color);
        }

        body.dark-mode .table tbody td {
            border-color: var(--border-color);
        }

        body.dark-mode .table-bordered {
            border-color: var(--border-color);
        }

        body.dark-mode .table-striped tbody tr:nth-of-type(odd) {
            background: var(--hover-bg);
        }

        body.dark-mode .table-hover tbody tr:hover {
            background: var(--hover-bg);
            color: var(--text-primary);
        }

        /* Dark Mode - Forms */
        body.dark-mode .form-control,
        body.dark-mode .form-select {
            background: var(--input-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode .form-control:focus,
        body.dark-mode .form-select:focus {
            background: var(--input-bg);
            border-color: #F25C05;
            color: var(--text-primary);
        }

        body.dark-mode .form-control::placeholder {
            color: var(--text-muted);
        }

        body.dark-mode .form-label {
            color: var(--text-primary);
        }

        /* Dark Mode - Modals */
        body.dark-mode .modal-content {
            background: var(--card-bg);
            border-color: var(--border-color);
        }

        body.dark-mode .modal-header {
            background: var(--hover-bg);
            border-color: var(--border-color);
        }

        body.dark-mode .modal-footer {
            border-color: var(--border-color);
        }

        body.dark-mode .modal-title {
            color: var(--text-primary);
        }

        body.dark-mode .btn-close {
            filter: invert(1);
        }

        /* Dark Mode - Alerts */
        body.dark-mode .alert {
            background: var(--card-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode .alert-light {
            background: var(--hover-bg);
        }

        /* Dark Mode - Badges */
        body.dark-mode .badge {
            color: white;
        }

        /* Dark Mode - List Groups */
        body.dark-mode .list-group-item {
            background: var(--card-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode .list-group-item:hover {
            background: var(--hover-bg);
        }

        /* Dark Mode - Pagination */
        body.dark-mode .page-link {
            background: var(--card-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode .page-link:hover {
            background: var(--hover-bg);
            color: #F25C05;
        }

        body.dark-mode .page-item.active .page-link {
            background: #F25C05;
            border-color: #F25C05;
        }

        /* Dark Mode - Progress Bars */
        body.dark-mode .progress {
            background: var(--hover-bg);
        }

        /* Dark Mode - Breadcrumb */
        body.dark-mode .breadcrumb {
            background: var(--card-bg);
        }

        body.dark-mode .breadcrumb-item a {
            color: var(--text-secondary);
        }

        body.dark-mode .breadcrumb-item.active {
            color: var(--text-primary);
        }

        /* Dark Mode - DataTables */
        body.dark-mode .dataTables_wrapper .dataTables_length,
        body.dark-mode .dataTables_wrapper .dataTables_filter,
        body.dark-mode .dataTables_wrapper .dataTables_info,
        body.dark-mode .dataTables_wrapper .dataTables_paginate {
            color: var(--text-primary);
        }

        body.dark-mode .dataTables_wrapper .dataTables_filter input {
            background: var(--input-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode div.dataTables_wrapper div.dataTables_length select {
            background: var(--input-bg);
            border-color: var(--border-color);
            color: var(--text-primary);
        }

        body.dark-mode .dataTables_wrapper .dataTables_length label,
        body.dark-mode .dataTables_wrapper .dataTables_filter label {
            color: var(--text-primary);
        }

        body.dark-mode .dataTables_empty {
            background: var(--card-bg) !important;
            color: var(--text-primary) !important;
        }

        body.dark-mode table.dataTable tbody tr {
            background: var(--card-bg);
        }

        body.dark-mode table.dataTable tbody td {
            color: var(--text-primary);
            background: var(--card-bg);
        }

        body.dark-mode table.dataTable.table-striped tbody tr:nth-of-type(odd) {
            background: var(--hover-bg);
        }

        body.dark-mode table.dataTable.table-striped tbody tr:nth-of-type(odd) td {
            background: var(--hover-bg);
        }

        body.dark-mode table.dataTable thead {
            background: var(--hover-bg);
        }

        body.dark-mode table.dataTable thead th {
            background: var(--hover-bg);
            color: var(--text-primary);
        }

        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button {
            background: var(--card-bg);
            color: var(--text-primary) !important;
            border-color: var(--border-color);
        }

        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button:hover {
            background: var(--hover-bg);
            color: #F25C05 !important;
            border-color: var(--border-color);
        }

        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button.current,
        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button.current:hover {
            background: #F25C05;
            color: white !important;
            border-color: #F25C05;
        }

        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button.disabled,
        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button.disabled:hover {
            color: var(--text-muted) !important;
        }

        body.dark-mode table.dataTable.no-footer {
            border-bottom-color: var(--border-color);
        }

        body.dark-mode .dataTables_wrapper .dataTables_scroll {
            background: var(--card-bg);
        }

        body.dark-mode .dataTables_wrapper .dataTables_scrollBody {
            background: var(--card-bg);
        }

        /* Dark Mode - Birthday Card & Custom Cards */
        body.dark-mode #birthday-card {
            background: linear-gradient(135deg, var(--card-bg) 0%, var(--hover-bg) 100%);
        }

        body.dark-mode .shadow,
        body.dark-mode .shadow-sm {
            box-shadow: 0 0.125rem 0.25rem var(--shadow) !important;
        }

        /* Dark Mode - Sidebar Navigation Active State */
        body.dark-mode .sidebar-bootstrap .nav-link.active {
            background: linear-gradient(90deg, rgba(242, 92, 5, 0.2) 0%, transparent 100%);
            color: #F25C05;
            border-left-color: #F25C05;
        }

        body.dark-mode .sidebar-bootstrap .sidebar-collapse .nav-link.active {
            background: linear-gradient(90deg, rgba(242, 92, 5, 0.2) 0%, transparent 100%);
            color: #F25C05;
        }

        /* Dark Mode - SweetAlert2 */
        body.dark-mode .swal2-popup {
            background: var(--card-bg) !important;
            color: var(--text-primary) !important;
        }

        body.dark-mode .swal2-title {
            color: var(--text-primary) !important;
        }

        body.dark-mode .swal2-html-container {
            color: var(--text-secondary) !important;
        }

        body.dark-mode .swal2-input,
        body.dark-mode .swal2-textarea {
            background: var(--input-bg) !important;
            border-color: var(--border-color) !important;
            color: var(--text-primary) !important;
        }

        body.dark-mode .swal2-input:focus,
        body.dark-mode .swal2-textarea:focus {
            border-color: #F25C05 !important;
        }

        body.dark-mode .swal2-close {
            color: var(--text-primary) !important;
        }

        body.dark-mode .swal2-loader {
            border-color: #F25C05 transparent #F25C05 transparent !important;
        }

        /* Icon-Only Transparent Buttons */
        .btn-icon-only {
            background: transparent !important;
            border: none !important;
            color: #6c757d;
            padding: 0.5rem;
            transition: all 0.3s ease;
            box-shadow: none !important;
        }

        .btn-icon-only:hover {
            color: #F25C05;
            background: transparent !important;
            transform: scale(1.2);
        }

        .btn-icon-only:focus {
            box-shadow: none !important;
            outline: none !important;
        }

        .btn-icon-only.btn-primary {
            color: #F25C05;
        }

        .btn-icon-only.btn-success {
            color: #28a745;
        }

        .btn-icon-only.btn-danger {
            color: #dc3545;
        }

        .btn-icon-only.btn-warning {
            color: #ffc107;
        }

        .btn-icon-only.btn-info {
            color: #17a2b8;
        }

        body.dark-mode .btn-icon-only {
            color: var(--text-secondary);
        }

        body.dark-mode .btn-icon-only:hover {
            color: #F25C05;
        }

        /* Override Bootstrap Primary Color to Orange Brand Color */
        .text-primary {
            color: #F25C05 !important;
        }

        .btn-primary {
            background-color: #F25C05 !important;
            border-color: #F25C05 !important;
        }

        .btn-primary:hover,
        .btn-primary:focus,
        .btn-primary:active {
            background-color: #d14d04 !important;
            border-color: #d14d04 !important;
        }

        .btn-outline-primary {
            color: #F25C05 !important;
            border-color: #F25C05 !important;
        }

        .btn-outline-primary:hover,
        .btn-outline-primary:focus,
        .btn-outline-primary:active {
            background-color: #F25C05 !important;
            border-color: #F25C05 !important;
            color: white !important;
        }

        .bg-primary {
            background-color: #F25C05 !important;
        }

        .border-primary {
            border-color: #F25C05 !important;
        }

        .badge.bg-primary {
            background-color: #F25C05 !important;
        }

        a.text-primary:hover,
        a.text-primary:focus {
            color: #d14d04 !important;
        }

        .alert-primary {
            background-color: #fff3e6 !important;
            border-color: #F25C05 !important;
            color: #d14d04 !important;
        }

        body.dark-mode .alert-primary {
            background-color: #2d1a0a !important;
            border-color: #F25C05 !important;
            color: #F25C05 !important;
        }

        /* Pagination Orange Brand Color */
        .pagination .page-item.active .page-link {
            background-color: #F25C05 !important;
            border-color: #F25C05 !important;
            color: white !important;
        }

        .pagination .page-link {
            color: #F25C05 !important;
        }

        .pagination .page-link:hover {
            background-color: #fff3e6 !important;
            border-color: #F25C05 !important;
            color: #d14d04 !important;
        }

        .pagination .page-link:focus {
            box-shadow: 0 0 0 0.2rem rgba(242, 92, 5, 0.25) !important;
        }

        /* DataTables Pagination */
        .dataTables_wrapper .dataTables_paginate .paginate_button.current,
        .dataTables_wrapper .dataTables_paginate .paginate_button.current:hover {
            background: #F25C05 !important;
            border-color: #F25C05 !important;
            color: white !important;
        }

        .dataTables_wrapper .dataTables_paginate .paginate_button:hover {
            background: #fff3e6 !important;
            border-color: #F25C05 !important;
            color: #d14d04 !important;
        }

        body.dark-mode .pagination .page-link {
            background-color: var(--card-bg);
            border-color: var(--border-color);
            color: #F25C05 !important;
        }

        body.dark-mode .pagination .page-item.active .page-link {
            background-color: #F25C05 !important;
            border-color: #F25C05 !important;
            color: white !important;
        }

        body.dark-mode .pagination .page-link:hover {
            background-color: var(--hover-bg) !important;
            border-color: #F25C05 !important;
            color: #F25C05 !important;
        }

        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button.current,
        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button.current:hover {
            background: #F25C05 !important;
            border-color: #F25C05 !important;
            color: white !important;
        }

        body.dark-mode .dataTables_wrapper .dataTables_paginate .paginate_button:hover {
            background: var(--hover-bg) !important;
            border-color: #F25C05 !important;
            color: #F25C05 !important;
        }

        /* Dark Mode - Topnav Dropdown */
        body.dark-mode .topnav-dropdown-menu {
            background: var(--card-bg);
            border-color: var(--border-color);
        }

        body.dark-mode .topnav-dropdown-header {
            background: var(--hover-bg);
            color: var(--text-primary);
            border-bottom-color: var(--border-color);
        }

        body.dark-mode .topnav-dropdown-item {
            color: var(--text-secondary);
        }

        body.dark-mode .topnav-dropdown-item:hover {
            background: var(--hover-bg) !important;
            color: #F25C05 !important;
        }

        body.dark-mode .topnav-dropdown-item:hover::before {
            background: #F25C05;
        }

        body.dark-mode .topnav-message-item {
            border-bottom-color: var(--border-color);
        }

        body.dark-mode .topnav-message-item:hover {
            background: var(--hover-bg);
        }

        body.dark-mode .topnav-message-title {
            color: var(--text-primary);
        }

        body.dark-mode .topnav-message-time {
            color: var(--text-muted);
        }
    </style>

    <?php if (isset($additional_css)): ?>
        <!-- Page-specific CSS -->
        <?php echo $additional_css; ?>
    <?php endif; ?>
</head>
<body>
    <?php
    $CI =& get_instance();
    $current_segment = $CI->uri->segment(2);
    ?>

    <!-- Sidebar -->
    <div class="sidebar-bootstrap" id="sidebar">
        <!-- Brand -->
        <a href="<?php echo base_url(); ?>" class="sidebar-brand text-decoration-none">
            <div class="sidebar-brand-icon">
                <i class="fas fa-user-circle"></i>
            </div>
            <div class="sidebar-brand-text">
                User Panel
            </div>
        </a>

        <!-- Dashboard -->
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'dashboard' || $current_segment == '') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/dashboard'); ?>">
                <i class="fas fa-tachometer-alt"></i>
                <span>Dashboard</span>
            </a>
        </nav>

        <hr class="sidebar-divider">

        <!-- Payments Section -->
        <div class="sidebar-heading">Payments</div>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'pending_payment') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/pending_payment'); ?>">
                <i class="fas fa-clock"></i>
                <span>Pending Payment</span>
            </a>
            <a class="nav-link <?php echo ($current_segment == 'completed_payment') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/completed_payment'); ?>">
                <i class="fas fa-check-circle"></i>
                <span>Completed Payment</span>
            </a>
        </nav>

        <hr class="sidebar-divider">

        <!-- Book Call Section -->
        <div class="sidebar-heading">Book Call</div>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'sendmessage') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/sendmessage'); ?>">
                <i class="fas fa-phone-alt"></i>
                <span>Request a call back</span>
            </a>
        </nav>

        <hr class="sidebar-divider">

        <!-- Messages Section -->
        <div class="sidebar-heading">Received Message</div>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'adminmessage') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/adminmessage'); ?>">
                <i class="fas fa-bell"></i>
                <span>Admin Message</span>
            </a>
        </nav>

        <hr class="sidebar-divider">

        <!-- Projects Section -->
        <div class="sidebar-heading">Projects Settings</div>
        <?php
        $project_pages = ['active_projects', 'competed_projects', 'hold_projects'];
        $is_project_page = in_array($current_segment, $project_pages);
        ?>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo $is_project_page ? 'active' : 'collapsed'; ?>"
               href="#projectsCollapse"
               data-bs-toggle="collapse"
               aria-expanded="<?php echo $is_project_page ? 'true' : 'false'; ?>">
                <i class="fas fa-tasks"></i>
                <span>Projects</span>
                <i class="fas fa-chevron-down ms-auto" style="font-size: 0.75rem;"></i>
            </a>
            <div class="collapse <?php echo $is_project_page ? 'show' : ''; ?> sidebar-collapse"
                 id="projectsCollapse">
                <div class="sidebar-collapse-header">Projects</div>
                <a class="nav-link <?php echo ($current_segment == 'active_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('users/active_projects'); ?>">
                    Active Projects
                </a>
                <a class="nav-link <?php echo ($current_segment == 'competed_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('users/competed_projects'); ?>">
                    Completed Projects
                </a>
                <a class="nav-link <?php echo ($current_segment == 'hold_projects') ? 'active' : ''; ?>"
                   href="<?php echo base_url('users/hold_projects'); ?>">
                    Hold Projects
                </a>
            </div>
        </nav>

        <hr class="sidebar-divider">

        <!-- Store Section -->
        <div class="sidebar-heading">Store</div>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'purchased-products') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/purchased-products'); ?>">
                <i class="fas fa-download"></i>
                <span>My Products</span>
            </a>
            <a class="nav-link"
               href="<?php echo base_url('store'); ?>"
               target="_blank">
                <i class="fas fa-shopping-cart"></i>
                <span>Browse Store</span>
            </a>
        </nav>

        <hr class="sidebar-divider">

        <!-- Database Monitor Section -->
        <div class="sidebar-heading">Database</div>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'db_monitor') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/db_monitor'); ?>">
                <i class="fas fa-database"></i>
                <span>DB Monitor</span>
            </a>
            <a class="nav-link <?php echo ($current_segment == 'cost_probe') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/cost_probe'); ?>">
                <i class="fas fa-calculator"></i>
                <span>Check Hosting Cost</span>
            </a>
        </nav>

        <hr class="sidebar-divider">

        <!-- Account Section -->
        <div class="sidebar-heading">Account</div>
        <nav class="nav flex-column">
            <a class="nav-link <?php echo ($current_segment == 'profile') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/profile'); ?>">
                <i class="fas fa-user"></i>
                <span>Profile</span>
            </a>
            <a class="nav-link <?php echo ($current_segment == 'general_setting') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/general_setting'); ?>">
                <i class="fas fa-cog"></i>
                <span>Settings</span>
            </a>
            <a class="nav-link <?php echo ($current_segment == 'profile_picture_update') ? 'active' : ''; ?>"
               href="<?php echo base_url('users/profile_picture_update'); ?>">
                <i class="fas fa-camera"></i>
                <span>Profile Picture</span>
            </a>
            <a class="nav-link"
               href="<?php echo base_url('login/logout'); ?>">
                <i class="fas fa-sign-out-alt"></i>
                <span>Logout</span>
            </a>
        </nav>

        <!-- Version Badge -->
        <div class="sidebar-version">
            <div class="sidebar-version-badge">
                <i class="fas fa-code-branch"></i>
                Version 2.3.4v
            </div>
        </div>
    </div>

    <!-- Top Navigation -->
    <nav class="topnav-bootstrap">
        <!-- Mobile Sidebar Toggle -->
        <button class="topnav-mobile-toggle" id="topnavSidebarToggle">
            <i class="fas fa-bars"></i>
        </button>

        <!-- Search Form -->
        <form class="topnav-search-form" action="<?php echo base_url('search'); ?>" method="GET">
            <div class="input-group">
                <input type="text" name="q" class="form-control topnav-search-input"
                       placeholder="Search pages, blog, store..."
                       value="<?php echo htmlspecialchars($this->input->get('q') ?? '', ENT_QUOTES, 'UTF-8'); ?>">
                <button class="btn topnav-search-btn ms-2" type="submit">
                    <i class="fas fa-search"></i>
                </button>
            </div>
        </form>

        <!-- Topbar Navigation -->
        <div class="topnav-nav">
            <!-- Real-time Clock -->
            <div class="topnav-clock d-flex flex-column align-items-center px-3 py-2 me-3">
                <div class="fw-bold text-nowrap" id="currentTime" style="color: #F25C05; font-family: monospace; font-size: 0.95rem;">00:00:00</div>
                <small class="text-muted text-nowrap" id="currentDate" style="font-size: 0.65rem;">Loading...</small>
            </div>

            <!-- Dark Mode Toggle -->
            <button class="topnav-icon-btn" id="darkModeToggle" title="Toggle Dark Mode">
                <i class="fas fa-moon" id="darkModeIcon"></i>
            </button>

            <!-- Messages Dropdown -->
            <div class="topnav-dropdown">
                <button class="topnav-icon-btn" id="messagesDropdownBtn">
                    <i class="fas fa-envelope"></i>
                    <?php
                    $unread_count = isset($unread_messages_count) ? $unread_messages_count : 0;
                    ?>
                    <span class="topnav-badge" id="unreadCount" style="<?php echo $unread_count == 0 ? 'display: none;' : ''; ?>">
                        <?php echo $unread_count; ?>
                    </span>
                </button>
                <div class="topnav-dropdown-menu" id="messagesDropdownMenu">
                    <div class="topnav-dropdown-header">
                        Message Center
                    </div>
                    <div id="messagesContainer" style="max-height: 300px; overflow-y: auto;">
                        <?php if (isset($unread_messages) && !empty($unread_messages)): ?>
                            <?php foreach ($unread_messages as $msg): ?>
                                <a href="<?php echo base_url('users/adminmessage'); ?>" class="topnav-message-item">
                                    <img src="https://ui-avatars.com/api/?name=Admin&background=F25C05&color=fff&size=60"
                                         alt="Admin" class="topnav-message-img">
                                    <div class="topnav-message-text">
                                        <div class="topnav-message-title"><?php echo htmlspecialchars($msg['subject'] ?? 'New Message'); ?></div>
                                        <div class="topnav-message-time">
                                            <?php
                                            if (isset($msg['created_at'])) {
                                                $time = strtotime($msg['created_at']);
                                                $diff = time() - $time;
                                                if ($diff < 60) {
                                                    echo 'Just now';
                                                } elseif ($diff < 3600) {
                                                    echo floor($diff / 60) . ' minutes ago';
                                                } elseif ($diff < 86400) {
                                                    echo floor($diff / 3600) . ' hours ago';
                                                } else {
                                                    echo floor($diff / 86400) . ' days ago';
                                                }
                                            }
                                            ?>
                                        </div>
                                    </div>
                                </a>
                            <?php endforeach; ?>
                        <?php else: ?>
                            <div class="text-center p-3 text-muted">
                                <i class="fas fa-inbox fa-2x mb-2"></i>
                                <p class="mb-0">No new messages</p>
                            </div>
                        <?php endif; ?>
                    </div>
                    <a class="topnav-dropdown-item text-center" href="<?php echo base_url('users/adminmessage'); ?>">
                        <small>Read More Messages</small>
                    </a>
                </div>
            </div>

            <!-- User Dropdown -->
            <div class="topnav-dropdown">
                <button class="topnav-user-btn" id="userDropdownBtn">
                    <span class="topnav-user-name">
                        <?php echo $this->session->userdata('username'); ?>
                    </span>
                    <?php
                    $email = $this->session->userdata('email');
                    $profile_picture = isset($user_data['profile_picture']) ? $user_data['profile_picture'] : null;

                    if (!empty($profile_picture) && file_exists('./uploads/profile_pictures/' . $profile_picture)): ?>
                        <img class="topnav-user-img"
                             src="<?php echo base_url('uploads/profile_pictures/' . $profile_picture); ?>"
                             alt="Profile Picture"
                             onerror="this.onerror=null; this.src='https://ui-avatars.com/api/?name=User&background=F25C05&color=fff&size=60';">
                    <?php else: ?>
                        <img class="topnav-user-img"
                             src="https://ui-avatars.com/api/?name=User&background=F25C05&color=fff&size=60"
                             alt="Default Profile Picture">
                    <?php endif; ?>
                </button>
                <div class="topnav-dropdown-menu" id="userDropdownMenu">
                    <a class="topnav-dropdown-item" href="<?php echo base_url('users/profile'); ?>">
                        <i class="fas fa-user"></i>
                        <span>Profile</span>
                    </a>
                    <a class="topnav-dropdown-item" href="<?php echo base_url('users/general_setting'); ?>">
                        <i class="fas fa-cog"></i>
                        <span>Settings</span>
                    </a>
                    <a class="topnav-dropdown-item" href="<?php echo base_url('users/profile_picture_update'); ?>">
                        <i class="fas fa-camera"></i>
                        <span>Profile Picture</span>
                    </a>
                    <a class="topnav-dropdown-item" href="<?php echo base_url('users/dashboard'); ?>">
                        <i class="fas fa-tachometer-alt"></i>
                        <span>Dashboard</span>
                    </a>
                    <div class="topnav-divider"></div>
                    <a class="topnav-dropdown-item" href="<?php echo base_url('login/logout'); ?>">
                        <i class="fas fa-sign-out-alt"></i>
                        <span>Logout</span>
                    </a>
                </div>
            </div>
        </div>
    </nav>

    <!-- Main Content -->
    <div class="main-content">
        <div class="container-fluid">
            <?php echo isset($content) ? $content : ''; ?>
        </div>

        <!-- Footer -->
        <footer class="py-3">
            <div class="d-flex justify-content-between align-items-center flex-wrap px-3">
                <span class="mb-0">&copy; Copyrights 2024 - <?= date('Y'); ?>. All rights reserved by Arknox Technology.</span>
                <span class="mb-0 small">Designed & Developed with ❤ by Arknox Technology</span>
            </div>
        </footer>
    </div>

    <!-- jQuery CDN -->
    <script src="https://code.jquery.com/jquery-3.7.0.min.js"></script>

    <!-- Bootstrap 5 JS CDN -->
    <script src="https://cdn.jsdelivr.net/npm/bootstrap@5.3.0/dist/js/bootstrap.bundle.min.js"></script>

    <!-- DataTables JS CDN -->
    <script src="https://cdn.datatables.net/1.13.6/js/jquery.dataTables.min.js"></script>
    <script src="https://cdn.datatables.net/1.13.6/js/dataTables.bootstrap5.min.js"></script>

    <!-- Shared User Panel JS -->
    <script src="<?php echo base_url('assets/js/user-panel.js'); ?>"></script>

    <!-- Profile Completion Modal -->
    <?php
    // Load User model to get profile completion data
    $CI =& get_instance();
    $CI->load->model('User_model');
    $email = $CI->session->userdata('email');
    $user_id = $CI->session->userdata('user_id');
    if ($user_id) {
        $profile_completion = $CI->User_model->check_profile_completion($user_id);
    }
    ?>

    <?php if (isset($profile_completion) && !$profile_completion['is_complete']): ?>
    <div class="modal fade" id="profileCompletionModal" tabindex="-1" role="dialog" aria-labelledby="profileCompletionModalLabel" aria-hidden="true">
        <div class="modal-dialog modal-lg" role="document">
            <div class="modal-content">
                <div class="modal-header bg-warning text-dark">
                    <h5 class="modal-title" id="profileCompletionModalLabel">
                        <i class="fas fa-user-check me-2"></i>Complete Your Profile
                    </h5>
                    <button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button>
                </div>
                <div class="modal-body">
                    <div class="row">
                        <div class="col-md-4">
                            <div class="text-center mb-4">
                                <div class="progress-circle mb-3" style="position: relative; width: 120px; height: 120px; margin: 0 auto;">
                                    <svg width="120" height="120" style="transform: rotate(-90deg);">
                                        <circle cx="60" cy="60" r="50" stroke="#e9ecef" stroke-width="8" fill="none"></circle>
                                        <circle cx="60" cy="60" r="50" stroke="#ffc107" stroke-width="8" fill="none"
                                                stroke-dasharray="<?php echo ($profile_completion['completion_percentage'] / 100) * 314; ?> 314"
                                                stroke-linecap="round"></circle>
                                    </svg>
                                    <div style="position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); font-size: 18px; font-weight: bold; color: #ffc107;">
                                        <?php echo $profile_completion['completion_percentage']; ?>%
                                    </div>
                                </div>
                                <h6 class="text-muted">Profile Completion</h6>
                                <p class="small text-muted">
                                    <?php echo $profile_completion['completed_fields']; ?> of <?php echo $profile_completion['total_fields']; ?> fields completed
                                </p>
                            </div>
                        </div>
                        <div class="col-md-8">
                            <h6 class="mb-3">
                                <i class="fas fa-exclamation-circle text-warning me-2"></i>
                                Missing Required Information
                            </h6>
                            <div class="alert alert-light border-start border-warning border-4">
                                <p class="mb-2">
                                    <strong>To access all features and start projects, please complete the following:</strong>
                                </p>
                                <ul class="mb-0">
                                    <?php foreach ($profile_completion['missing_fields'] as $field): ?>
                                        <li class="mb-1">
                                            <i class="fas fa-times-circle text-danger me-2"></i>
                                            <strong><?php echo $field['label']; ?></strong>
                                            <?php if ($field['field'] === 'phone'): ?>
                                                <small class="text-muted">- Required for OTP verification</small>
                                            <?php elseif ($field['field'] === 'kyc_document'): ?>
                                                <small class="text-muted">- Upload Aadhaar, Voter ID, Driving License, or Passport</small>
                                            <?php elseif ($field['field'] === 'gender'): ?>
                                                <small class="text-muted">- Select Male, Female, or Other</small>
                                            <?php elseif ($field['field'] === 'dob'): ?>
                                                <small class="text-muted">- Your date of birth for verification</small>
                                            <?php endif; ?>
                                        </li>
                                    <?php endforeach; ?>
                                </ul>
                            </div>

                            <div class="alert alert-info">
                                <h6 class="alert-heading">
                                    <i class="fas fa-info-circle me-2"></i>Why is this required?
                                </h6>
                                <ul class="mb-0 small">
                                    <li>KYC verification ensures secure transactions</li>
                                    <li>Phone number is required for project updates and OTP verification</li>
                                    <li>Complete profiles help us provide better service</li>
                                    <li>Required for compliance with government regulations</li>
                                </ul>
                            </div>
                        </div>
                    </div>
                </div>
                <div class="modal-footer">
                    <button type="button" class="btn btn-secondary" data-bs-dismiss="modal">
                        <i class="fas fa-times me-1"></i>Later
                    </button>
                    <a href="<?php echo base_url('users/general_setting'); ?>" class="btn btn-warning">
                        <i class="fas fa-edit me-1"></i>Complete Profile Now
                    </a>
                </div>
            </div>
        </div>
    </div>

    <script>
    $(document).ready(function() {
        // Auto-show modal on page load if profile is incomplete
        setTimeout(function() {
            var modal = new bootstrap.Modal(document.getElementById('profileCompletionModal'));
            modal.show();
        }, 2000);
    });
    </script>
    <?php endif; ?>

    <?php if (isset($additional_js)): ?>
        <!-- Page-specific JavaScript -->
        <?php echo $additional_js; ?>
    <?php endif; ?>

    <!-- Dark Mode Toggle Script -->
    <script>
    $(document).ready(function() {
        // Check if dark mode was previously enabled
        if (localStorage.getItem('darkMode') === 'enabled') {
            $('body').addClass('dark-mode');
            $('#darkModeIcon').removeClass('fa-moon').addClass('fa-sun');
        }

        // Toggle dark mode
        $('#darkModeToggle').on('click', function() {
            $('body').toggleClass('dark-mode');

            // Update icon
            if ($('body').hasClass('dark-mode')) {
                $('#darkModeIcon').removeClass('fa-moon').addClass('fa-sun');
                localStorage.setItem('darkMode', 'enabled');
            } else {
                $('#darkModeIcon').removeClass('fa-sun').addClass('fa-moon');
                localStorage.setItem('darkMode', 'disabled');
            }
        });
    });
    </script>

    <!-- Real-time Clock Script -->
    <script>
    $(document).ready(function() {
        // Get server time from PHP
        var serverTime = new Date('<?php echo date('Y-m-d H:i:s'); ?>');

        function updateClock() {
            // Increment time by 1 second
            serverTime.setSeconds(serverTime.getSeconds() + 1);

            // Format time (HH:MM:SS)
            var hours = serverTime.getHours().toString().padStart(2, '0');
            var minutes = serverTime.getMinutes().toString().padStart(2, '0');
            var seconds = serverTime.getSeconds().toString().padStart(2, '0');
            var timeString = hours + ':' + minutes + ':' + seconds;

            // Format date (Day, DD Mon YYYY)
            var days = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
            var months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
            var dayName = days[serverTime.getDay()];
            var day = serverTime.getDate().toString().padStart(2, '0');
            var month = months[serverTime.getMonth()];
            var year = serverTime.getFullYear();
            var dateString = dayName + ', ' + day + ' ' + month + ' ' + year;

            // Update the display
            $('#currentTime').text(timeString);
            $('#currentDate').text(dateString);
        }

        // Update immediately
        updateClock();

        // Update every second
        setInterval(updateClock, 1000);
    });
    </script>
</body>
</html>
