/**
 * ARknox User Panel - Shared JavaScript
 * Contains common functionality for the user dashboard
 */

(function() {
    'use strict';

    // ========================================
    // SIDEBAR & NAVIGATION
    // ========================================

    /**
     * Initialize sidebar toggle functionality
     */
    function initSidebar() {
        const sidebar = document.getElementById('sidebar');
        const sidebarToggle = document.getElementById('sidebarToggle');
        const topnavToggle = document.getElementById('topnavSidebarToggle');

        // Handle bottom toggle button (if exists)
        if (sidebarToggle && sidebar) {
            sidebarToggle.addEventListener('click', function() {
                sidebar.classList.toggle('show');
            });
        }

        // Close sidebar when clicking outside on mobile
        if (sidebar) {
            document.addEventListener('click', function(event) {
                if (window.innerWidth <= 768) {
                    const clickedInsideSidebar = sidebar.contains(event.target);
                    const clickedBottomToggle = sidebarToggle && sidebarToggle.contains(event.target);
                    const clickedTopToggle = topnavToggle && topnavToggle.contains(event.target);

                    if (!clickedInsideSidebar && !clickedBottomToggle && !clickedTopToggle) {
                        sidebar.classList.remove('show');
                    }
                }
            });
        }
    }

    /**
     * Initialize dropdown menus
     */
    function initDropdowns() {
        // Messages Dropdown
        const messagesBtn = document.getElementById('messagesDropdownBtn');
        const messagesMenu = document.getElementById('messagesDropdownMenu');
        const userBtn = document.getElementById('userDropdownBtn');
        const userMenu = document.getElementById('userDropdownMenu');

        if (messagesBtn && messagesMenu) {
            messagesBtn.addEventListener('click', function(e) {
                e.stopPropagation();
                messagesMenu.classList.toggle('show');
                if (userMenu) userMenu.classList.remove('show');
            });
        }

        if (userBtn && userMenu) {
            userBtn.addEventListener('click', function(e) {
                e.stopPropagation();
                userMenu.classList.toggle('show');
                if (messagesMenu) messagesMenu.classList.remove('show');
            });
        }

        // Close dropdowns when clicking outside
        document.addEventListener('click', function() {
            if (messagesMenu) messagesMenu.classList.remove('show');
            if (userMenu) userMenu.classList.remove('show');
        });

        // Mobile Sidebar Toggle from Topnav
        const topnavToggle = document.getElementById('topnavSidebarToggle');
        const sidebar = document.getElementById('sidebar');

        if (topnavToggle && sidebar) {
            topnavToggle.addEventListener('click', function() {
                sidebar.classList.toggle('show');
            });
        }
    }

    // ========================================
    // UNIVERSAL DELETE FUNCTIONALITY
    // ========================================

    /**
     * Universal delete handler for any record
     * Usage: Add class 'delete-record' and data attributes:
     * - data-id: Record ID to delete
     * - data-url: Delete endpoint URL (optional, defaults to Users/delete_record)
     * - data-table: Table name (optional, for default endpoint)
     * - data-reload: 'datatable' to reload DataTable, 'page' to reload page, or DataTable ID
     */
    function initUniversalDelete() {
        $(document).on('click', '.delete-record', function(e) {
            e.preventDefault();

            const $btn = $(this);
            const recordId = $btn.data('id');
            const deleteUrl = $btn.data('url') || base_url + 'Users/delete_record';
            const tableName = $btn.data('table');
            const reloadType = $btn.data('reload') || 'page';
            const confirmTitle = $btn.data('confirm-title') || 'Are you sure?';
            const confirmText = $btn.data('confirm-text') || 'This action cannot be undone!';

            if (!recordId) {
                showError('Error', 'Record ID is required');
                return;
            }

            showConfirm(
                confirmTitle,
                confirmText,
                function() {
                    showLoading('Deleting...');

                    $.ajax({
                        url: deleteUrl,
                        type: 'POST',
                        data: {
                            id: recordId,
                            table: tableName
                        },
                        success: function(response) {
                            try {
                                const result = typeof response === 'string' ? JSON.parse(response) : response;

                                closeAlert();

                                if (result.status === 'success') {
                                    showSuccess('Deleted!', result.message || 'Record has been deleted successfully.');

                                    // Handle different reload types
                                    if (reloadType === 'page') {
                                        setTimeout(() => location.reload(), 1000);
                                    } else if (reloadType === 'datatable') {
                                        // Find and reload any DataTable on the page
                                        if ($.fn.DataTable && $.fn.DataTable.isDataTable('table')) {
                                            $('table').DataTable().ajax.reload();
                                        } else {
                                            location.reload();
                                        }
                                    } else if (reloadType.startsWith('#')) {
                                        // Reload specific DataTable by ID
                                        if ($.fn.DataTable && $.fn.DataTable.isDataTable(reloadType)) {
                                            $(reloadType).DataTable().ajax.reload();
                                        }
                                    } else if (reloadType === 'row') {
                                        // Just remove the row with animation
                                        $btn.closest('tr').fadeOut(400, function() {
                                            $(this).remove();
                                        });
                                    }
                                } else {
                                    showError('Error!', result.message || 'Failed to delete the record.');
                                }
                            } catch (e) {
                                closeAlert();
                                showError('Error!', 'Invalid response from server.');
                            }
                        },
                        error: function(xhr) {
                            closeAlert();
                            showError('Error!', xhr.responseJSON?.message || 'Server error. Please try again.');
                        }
                    });
                }
            );
        });
    }

    // ========================================
    // MESSAGES FUNCTIONALITY
    // ========================================
    // AJAX removed - messages now loaded directly from PHP

    // ========================================
    // DATATABLES INITIALIZATION
    // ========================================

    /**
     * Initialize DataTables with common settings
     */
    window.initDataTable = function(selector, options) {
        const defaultOptions = {
            "pageLength": 10,
            "ordering": true,
            "searching": true,
            "language": {
                "emptyTable": "No data available",
                "info": "Showing _START_ to _END_ of _TOTAL_ entries",
                "infoEmpty": "Showing 0 to 0 of 0 entries",
                "infoFiltered": "(filtered from _MAX_ total entries)",
                "lengthMenu": "Show _MENU_ entries",
                "search": "Search:",
                "paginate": {
                    "first": "First",
                    "last": "Last",
                    "next": "Next",
                    "previous": "Previous"
                }
            },
            "responsive": true
        };

        const mergedOptions = Object.assign({}, defaultOptions, options || {});
        return $(selector).DataTable(mergedOptions);
    };

    // ========================================
    // UTILITY FUNCTIONS
    // ========================================

    /**
     * Escape HTML to prevent XSS
     */
    function escapeHtml(text) {
        const map = {
            '&': '&amp;',
            '<': '&lt;',
            '>': '&gt;',
            '"': '&quot;',
            "'": '&#039;'
        };
        return text.replace(/[&<>"']/g, function(m) { return map[m]; });
    }

    /**
     * Show SweetAlert2 success message
     */
    window.showSuccess = function(title, message) {
        Swal.fire({
            icon: 'success',
            title: title || 'Success!',
            text: message || 'Operation completed successfully',
            confirmButtonColor: '#F25C05'
        });
    };

    /**
     * Show SweetAlert2 error message
     */
    window.showError = function(title, message) {
        Swal.fire({
            icon: 'error',
            title: title || 'Error!',
            text: message || 'Something went wrong',
            confirmButtonColor: '#F25C05'
        });
    };

    /**
     * Show SweetAlert2 confirmation dialog
     */
    window.showConfirm = function(title, message, callback) {
        Swal.fire({
            title: title || 'Are you sure?',
            text: message || 'You won\'t be able to revert this!',
            icon: 'warning',
            showCancelButton: true,
            confirmButtonColor: '#F25C05',
            cancelButtonColor: '#6c757d',
            confirmButtonText: 'Yes, proceed!',
            cancelButtonText: 'Cancel'
        }).then((result) => {
            if (result.isConfirmed && typeof callback === 'function') {
                callback();
            }
        });
    };

    /**
     * Show loading spinner
     */
    window.showLoading = function(message) {
        Swal.fire({
            title: message || 'Please wait...',
            allowOutsideClick: false,
            allowEscapeKey: false,
            didOpen: () => {
                Swal.showLoading();
            }
        });
    };

    /**
     * Close SweetAlert2
     */
    window.closeAlert = function() {
        Swal.close();
    };

    /**
     * Format currency
     */
    window.formatCurrency = function(amount, currency) {
        currency = currency || '₹';
        return currency + ' ' + parseFloat(amount).toFixed(2).replace(/\d(?=(\d{3})+\.)/g, '$&,');
    };

    /**
     * Format date with moment.js
     */
    window.formatDate = function(date, format) {
        format = format || 'MMM DD, YYYY';
        return moment(date).format(format);
    };

    /**
     * Get time ago with moment.js
     */
    window.timeAgo = function(date) {
        return moment(date).fromNow();
    };

    // ========================================
    // INITIALIZATION
    // ========================================

    /**
     * Initialize all components when DOM is ready
     */
    document.addEventListener('DOMContentLoaded', function() {
        // Initialize components
        initSidebar();
        initDropdowns();
        initUniversalDelete();

        // Ensure base_url is defined
        if (typeof base_url === 'undefined') {
            console.warn('base_url is not defined. Some features may not work correctly.');
            window.base_url = '/'; // Fallback
        }
    });

})();
