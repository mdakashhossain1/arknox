<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * Environment Helper
 *
 * This helper provides functions to access environment variables
 * loaded by vlucas/phpdotenv library.
 */

if (!function_exists('load_env')) {
    /**
     * Load environment variables from .env file using vlucas/phpdotenv
     *
     * @param string $path Path to the directory containing .env file (defaults to FCPATH)
     * @return bool True if file was loaded, false otherwise
     */
    function load_env($path = null)
    {
        if ($path === null) {
            $path = FCPATH;
        }

        if (!file_exists($path . '.env')) {
            return false;
        }

        try {
            // Load Composer autoloader if not already loaded
            if (!class_exists('Dotenv\Dotenv')) {
                require_once(FCPATH . 'vendor/autoload.php');
            }

            $dotenv = Dotenv\Dotenv::createImmutable($path);
            $dotenv->load();
            return true;
        } catch (Exception $e) {
            // Log error if needed
            return false;
        }
    }
}

if (!function_exists('env')) {
    /**
     * Get an environment variable with optional default value
     * Uses $_ENV superglobal populated by vlucas/phpdotenv
     *
     * @param string $key The environment variable key
     * @param mixed $default Default value if key is not found
     * @return mixed The environment variable value or default
     */
    function env($key, $default = null)
    {
        // Check $_ENV first (populated by vlucas/phpdotenv)
        if (array_key_exists($key, $_ENV)) {
            $value = $_ENV[$key];
        } elseif (array_key_exists($key, $_SERVER)) {
            $value = $_SERVER[$key];
        } else {
            $value = getenv($key);
            if ($value === false) {
                return $default;
            }
        }

        // Convert string representations of boolean values
        switch (strtolower($value)) {
            case 'true':
            case '(true)':
                return true;
            case 'false':
            case '(false)':
                return false;
            case 'empty':
            case '(empty)':
                return '';
            case 'null':
            case '(null)':
                return null;
        }

        return $value;
    }
}
