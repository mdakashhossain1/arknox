<?php
defined('BASEPATH') or exit('No direct script access allowed');

/*
|--------------------------------------------------------------------------
| SMS Configuration
|--------------------------------------------------------------------------
|
| This file contains the configuration for SMS services
|
*/

// Fast2SMS Configuration
$config['fast2sms'] = [
    'api_key' => '3TfSl6sVq8Y2EF0ar9QZRIuBb1gnzLkemHhOPXcDwoGpUy7WAjd2FVhEUBvQSCwA5HxyMfXYqmDtkZnz',
    'sender_id' => 'ARKNOX',
    'api_url' => 'https://www.fast2sms.com/dev/bulkV2',
    'route_otp' => 'otp', // Route for OTP messages
    'route_dlt' => 'dlt', // Route for DLT template messages
    'flash' => 1 // Flash SMS setting
];

// SMS Templates Configuration
$config['sms_templates'] = [
    'birthday_wish' => [
        'template_id' => '197635',
        'variables' => ['username'] // Variables: username
    ],
    'thank_you_shopping' => [
        'template_id' => '197636',
        'variables' => ['username', 'amount'] // Variables: username, amount
    ],
    'payment_failed' => [
        'template_id' => '197637',
        'variables' => ['username', 'amount'] // Variables: username, amount
    ],
    'project_payment_received' => [
        'template_id' => '197638',
        'variables' => ['username', 'amount'] // Variables: username, amount
    ],
    'pending_payment_notification' => [
        'template_id' => '197639',
        'variables' => ['username', 'amount'] // Variables: username, amount
    ],
    'otp_sms' => [
        'template_id' => '197640',
        'variables' => ['username', 'otp'] // Variables: username, otp
    ]
];

// OTP Configuration
$config['otp'] = [
    'length' => 6, // OTP length
    'expiry_minutes' => 10, // OTP expiry time in minutes
    'max_attempts_per_hour' => 3, // Maximum OTP requests per hour per phone
    'rate_limit_window' => 60 // Rate limit window in minutes
];
