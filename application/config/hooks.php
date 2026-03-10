<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/*
| -------------------------------------------------------------------------
| Hooks
| -------------------------------------------------------------------------
| This file lets you define "hooks" to extend CI without hacking the core
| files.  Please see the user guide for info:
|
|	https://codeigniter.com/userguide3/general/hooks.html
|
*/

/*
| -------------------------------------------------------------------------
| Timezone Hook
| -------------------------------------------------------------------------
| This hook sets the MySQL timezone to match PHP timezone (Asia/Kolkata)
|
*/
$hook['post_controller_constructor'][] = array(
    'class'    => 'TimezoneHook',
    'function' => 'set_timezone',
    'filename' => 'TimezoneHook.php',
    'filepath' => 'hooks'
);

/*
| -------------------------------------------------------------------------
| Maintenance Mode Hook
| -------------------------------------------------------------------------
| This hook checks if maintenance mode is enabled and redirects users
| to the maintenance page if it is active.
|
*/
$hook['post_controller_constructor'][] = array(
    'class'    => 'MaintenanceHook',
    'function' => 'check_maintenance_mode',
    'filename' => 'MaintenanceHook.php',
    'filepath' => 'hooks'
);
