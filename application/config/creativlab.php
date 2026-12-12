<?php
defined('BASEPATH') or exit('No direct script access allowed');

/*
| CreativLab ArknoxMonitor API
| Set CREATIVLAB_MONITOR_SECRET in your server environment or update directly here.
*/
$config['creativlab_monitor_url']    = $_ENV['CREATIVLAB_MONITOR_URL']    ?? 'https://www.creativlab.in/arknox-monitor';
$config['creativlab_monitor_secret'] = $_ENV['CREATIVLAB_MONITOR_SECRET'] ?? '';
