<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/**
 * Layout Helper
 *
 * This helper provides functions to manage content sections for the master layout.
 * It allows views to define additional CSS and JavaScript that should be injected
 * into the master layout's head and footer sections.
 *
 * @package     ARknox
 * @subpackage  Helpers
 * @category    Layout Management
 */

// ========================================
// CONTENT SECTION STORAGE
// ========================================

// Global storage for content sections
if (!isset($GLOBALS['layout_sections'])) {
    $GLOBALS['layout_sections'] = array(
        'additional_css' => '',
        'additional_js' => ''
    );
}

// ========================================
// CSS MANAGEMENT FUNCTIONS
// ========================================

/**
 * Start capturing CSS content
 *
 * Usage in view:
 * <?php start_css(); ?>
 * <style>
 *     .custom-class { color: red; }
 * </style>
 * <?php end_css(); ?>
 *
 * @return void
 */
if (!function_exists('start_css')) {
    function start_css() {
        ob_start();
    }
}

/**
 * End capturing CSS content and store it
 *
 * @return void
 */
if (!function_exists('end_css')) {
    function end_css() {
        $css_content = ob_get_clean();
        $GLOBALS['layout_sections']['additional_css'] .= $css_content;
    }
}

/**
 * Add inline CSS directly
 *
 * @param string $css The CSS content to add
 * @return void
 */
if (!function_exists('add_css')) {
    function add_css($css) {
        $GLOBALS['layout_sections']['additional_css'] .= $css;
    }
}

/**
 * Add CSS file link
 *
 * @param string $href The CSS file URL or path
 * @param string $media Optional media attribute (default: 'all')
 * @return void
 */
if (!function_exists('add_css_file')) {
    function add_css_file($href, $media = 'all') {
        $CI =& get_instance();

        // If it doesn't start with http, assume it's a local file and add base_url
        if (strpos($href, 'http') !== 0) {
            $href = base_url($href);
        }

        $link = '<link rel="stylesheet" href="' . $href . '" media="' . $media . '">' . "\n";
        $GLOBALS['layout_sections']['additional_css'] .= $link;
    }
}

/**
 * Get all additional CSS content
 *
 * @return string
 */
if (!function_exists('get_css')) {
    function get_css() {
        return isset($GLOBALS['layout_sections']['additional_css']) ? $GLOBALS['layout_sections']['additional_css'] : '';
    }
}

// ========================================
// JAVASCRIPT MANAGEMENT FUNCTIONS
// ========================================

/**
 * Start capturing JavaScript content
 *
 * Usage in view:
 * <?php start_js(); ?>
 * <script>
 *     console.log('Hello World');
 * </script>
 * <?php end_js(); ?>
 *
 * @return void
 */
if (!function_exists('start_js')) {
    function start_js() {
        ob_start();
    }
}

/**
 * End capturing JavaScript content and store it
 *
 * @return void
 */
if (!function_exists('end_js')) {
    function end_js() {
        $js_content = ob_get_clean();
        $GLOBALS['layout_sections']['additional_js'] .= $js_content;
    }
}

/**
 * Add inline JavaScript directly
 *
 * @param string $js The JavaScript content to add
 * @param bool $wrap_in_script_tags Whether to wrap in <script> tags (default: true)
 * @return void
 */
if (!function_exists('add_js')) {
    function add_js($js, $wrap_in_script_tags = true) {
        if ($wrap_in_script_tags) {
            $js = '<script>' . "\n" . $js . "\n" . '</script>' . "\n";
        }
        $GLOBALS['layout_sections']['additional_js'] .= $js;
    }
}

/**
 * Add JavaScript file
 *
 * @param string $src The JavaScript file URL or path
 * @param bool $defer Whether to add defer attribute (default: false)
 * @return void
 */
if (!function_exists('add_js_file')) {
    function add_js_file($src, $defer = false) {
        $CI =& get_instance();

        // If it doesn't start with http, assume it's a local file and add base_url
        if (strpos($src, 'http') !== 0) {
            $src = base_url($src);
        }

        $script = '<script src="' . $src . '"';
        if ($defer) {
            $script .= ' defer';
        }
        $script .= '></script>' . "\n";

        $GLOBALS['layout_sections']['additional_js'] .= $script;
    }
}

/**
 * Get all additional JavaScript content
 *
 * @return string
 */
if (!function_exists('get_js')) {
    function get_js() {
        return isset($GLOBALS['layout_sections']['additional_js']) ? $GLOBALS['layout_sections']['additional_js'] : '';
    }
}

// ========================================
// CONTENT MANAGEMENT FUNCTIONS
// ========================================

/**
 * Start capturing main content
 *
 * Usage in view:
 * <?php start_content(); ?>
 * <div>Your content here</div>
 * <?php end_content(); ?>
 *
 * @return void
 */
if (!function_exists('start_content')) {
    function start_content() {
        ob_start();
    }
}

/**
 * End capturing main content and store it
 *
 * @return void
 */
if (!function_exists('end_content')) {
    function end_content() {
        $content = ob_get_clean();
        $GLOBALS['layout_sections']['content'] = $content;
    }
}

/**
 * Get main content
 *
 * @return string
 */
if (!function_exists('get_content')) {
    function get_content() {
        return isset($GLOBALS['layout_sections']['content']) ? $GLOBALS['layout_sections']['content'] : '';
    }
}

// ========================================
// LAYOUT RENDERING FUNCTIONS
// ========================================

/**
 * Render a view with the master layout
 *
 * This function should be called from the controller instead of $this->load->view()
 *
 * @param string $view_file The view file to render (without .php extension)
 * @param array $data Data to pass to the view
 * @param bool $return Whether to return the output or display it (default: false)
 * @return string|void
 */
if (!function_exists('render_with_layout')) {
    function render_with_layout($view_file, $data = array(), $return = false) {
        $CI =& get_instance();

        // Clear previous content sections
        $GLOBALS['layout_sections'] = array(
            'additional_css' => '',
            'additional_js' => '',
            'content' => ''
        );

        // Load the view content and capture it
        $content = $CI->load->view($view_file, $data, true);

        // Pass content and sections to master layout
        $layout_data = array_merge($data, array(
            'content' => get_content() ?: $content,
            'additional_css' => get_css(),
            'additional_js' => get_js()
        ));

        // Render master layout
        if ($return) {
            return $CI->load->view('users/master_layout', $layout_data, true);
        } else {
            $CI->load->view('users/master_layout', $layout_data);
        }
    }
}

/**
 * Clear all content sections
 *
 * @return void
 */
if (!function_exists('clear_sections')) {
    function clear_sections() {
        $GLOBALS['layout_sections'] = array(
            'additional_css' => '',
            'additional_js' => '',
            'content' => ''
        );
    }
}

// ========================================
// HELPER UTILITIES
// ========================================

/**
 * Set page title dynamically
 *
 * @param string $title The page title
 * @return void
 */
if (!function_exists('set_title')) {
    function set_title($title) {
        $CI =& get_instance();
        $CI->load->vars(array('title' => $title));
    }
}

/**
 * Add base_url script tag for JavaScript
 * This makes base_url available in JavaScript as a global variable
 *
 * @return string
 */
if (!function_exists('base_url_script')) {
    function base_url_script() {
        return '<script>var base_url = "' . base_url() . '";</script>' . "\n";
    }
}
