<?php
defined('BASEPATH') OR exit('No direct script access allowed');

/*
| -------------------------------------------------------------------------
| URI ROUTING
| -------------------------------------------------------------------------
| This file lets you re-map URI requests to specific controller functions.
|
| Typically there is a one-to-one relationship between a URL string
| and its corresponding controller class/method. The segments in a
| URL normally follow this pattern:
|
|	example.com/class/method/id/
|
| In some instances, however, you may want to remap this relationship
| so that a different class/function is called than the one
| corresponding to the URL.
|
| Please see the user guide for complete details:
|
|	https://codeigniter.com/userguide3/general/routing.html
|
| -------------------------------------------------------------------------
| RESERVED ROUTES
| -------------------------------------------------------------------------
|
| There are three reserved routes:
|
|	$route['default_controller'] = 'welcome';
|
| This route indicates which controller class should be loaded if the
| URI contains no data. In the above example, the "welcome" class
| would be loaded.
|
|	$route['404_override'] = 'errors/page_missing';
|
| This route will tell the Router which controller/method to use if those
| provided in the URL cannot be matched to a valid route.
|
|	$route['translate_uri_dashes'] = FALSE;
|
| This is not exactly a route, but allows you to automatically route
| controller and method names that contain dashes. '-' isn't a valid
| class or method name character, so it requires translation.
| When you set this option to TRUE, it will replace ALL dashes in the
| controller and method URI segments.
|
| Examples:	my-controller/index	-> my_controller/index
|		my-controller/my-method	-> my_controller/my_method
*/

$route['404_override'] = 'ErrorControllers';
$route['500_override'] = 'ErrorControllers/override_internal_server_error';
$route['translate_uri_dashes'] = FALSE;

$route['default_controller'] = 'home';

// SEO monthly service (admin)
$route['admin/seo_services'] = 'SeoServices/index';
$route['admin/seo_services/(create|amount|period_amount|status|delete)'] = 'SeoServices/$1';
$route['admin/seo_services/periods/(:num)'] = 'SeoServices/periods/$1';
$route['users/payment_invoice/(:num)'] = 'Users/payment_invoice/$1';
$route['about'] = 'home/about';
$route['services'] = 'home/services';
$route['contact'] = 'home/contact';
$route['project-terms'] = 'home/project_terms';
$route['terms'] = 'home/terms';
$route['privacy'] = 'home/privacy';
$route['refund-cancellation-policy'] = 'home/refund_cancellation_policy';
$route['return'] = 'home/return';
$route['shipping'] = 'home/shipping';
$route['contact/submit'] = 'contact/submit';
$route['login'] = 'Login';
$route['certificate'] = 'home/certificate';
$route['portfolio'] = 'home/portfolio';
$route['faq'] = 'home/faq';
$route['testimonials'] = 'home/testimonials';
$route['ceo'] = 'home/ceo';

/* -------------   Global Search routes     -------------------*/
$route['search'] = 'search/index';
$route['search/page/(:num)'] = 'search/index/$1';
$route['search/suggestions'] = 'search/suggestions';
$route['search/quick'] = 'search/quick_search';
$route['search/api/suggestions'] = 'search/suggestions';
$route['search/api/quick'] = 'search/quick_search';

/* -------------   Blog Search routes     -------------------*/
$route['blog/search'] = 'blog/search';
$route['blog/search/page/(:num)'] = 'blog/search/$1';

/* -------------   blog routes (public)     -------------------*/
$route['blog'] = 'blog/index';
$route['blog/page/(:num)'] = 'blog/index/$1';
$route['blog/post/(:any)'] = 'blog/post/$1';
$route['blog/category/(:any)'] = 'blog/category/$1';
$route['blog/category/(:any)/page/(:num)'] = 'blog/category/$1/$2';
$route['blog/tag/(:any)'] = 'blog/tag/$1';
$route['blog/tag/(:any)/page/(:num)'] = 'blog/tag/$1/$2';

/* -------------   blog routes (admin CRUD)     -------------------*/
// Blog Posts CRUD
$route['admin/blog_posts'] = 'admin/blog_posts';
$route['admin/add_blog_post'] = 'admin/add_blog_post';
$route['admin/create_blog_post'] = 'admin/create_blog_post';
$route['admin/save_blog_post'] = 'admin/save_blog_post';
$route['admin/edit_blog_post/(:num)'] = 'admin/edit_blog_post/$1';
$route['admin/update_blog_post/(:num)'] = 'admin/update_blog_post/$1';
$route['admin/delete_blog_post/(:num)'] = 'admin/delete_blog_post/$1';
$route['admin/toggle_blog_post_status/(:num)'] = 'admin/toggle_blog_post_status/$1';

// Blog Categories CRUD
$route['admin/blog_categories'] = 'admin/blog_categories';
$route['admin/add_blog_category'] = 'admin/add_blog_category';
$route['admin/create_blog_category'] = 'admin/create_blog_category';
$route['admin/save_blog_category'] = 'admin/save_blog_category';
$route['admin/edit_blog_category/(:num)'] = 'admin/edit_blog_category/$1';
$route['admin/update_blog_category/(:num)'] = 'admin/update_blog_category/$1';
$route['admin/delete_blog_category/(:num)'] = 'admin/delete_blog_category/$1';

// Blog Tags CRUD
$route['admin/blog_tags'] = 'admin/blog_tags';
$route['admin/add_blog_tag'] = 'admin/add_blog_tag';
$route['admin/create_blog_tag'] = 'admin/create_blog_tag';
$route['admin/save_blog_tag'] = 'admin/save_blog_tag';
$route['admin/edit_blog_tag/(:num)'] = 'admin/edit_blog_tag/$1';
$route['admin/update_blog_tag/(:num)'] = 'admin/update_blog_tag/$1';
$route['admin/delete_blog_tag/(:num)'] = 'admin/delete_blog_tag/$1';

// Blog API routes (for AJAX operations)
$route['admin/api/blog_posts'] = 'admin/api_blog_posts';
$route['admin/api/blog_categories'] = 'admin/api_blog_categories';
$route['admin/api/blog_tags'] = 'admin/api_blog_tags';

/* -------------   Store routes (public)     -------------------*/
// Store frontend routes
$route['store'] = 'store/index';
$route['store/page/(:num)'] = 'store/page/$1';
$route['store/product/(:any)'] = 'store/product/$1';
$route['store/category/(:any)'] = 'store/category/$1';
$route['store/category/(:any)/page/(:num)'] = 'store/category/$1/$2';
$route['store/search'] = 'store/search';
$route['store/search/page/(:num)'] = 'store/search/$1';

/* -------------   Store cart routes     -------------------*/
$route['store/cart'] = 'Store/cart';
$route['store/checkout'] = 'Store/checkout';
$route['store/add-to-cart'] = 'Store/add_to_cart';
$route['store/remove-from-cart'] = 'Store/remove_from_cart';
$route['store/get-cart-data'] = 'Store/get_cart_data';


// Store payment routes
$route['store/payment/create-order'] = 'StorePayment/create_order';
$route['store/payment/verify'] = 'StorePayment/verify_payment';
$route['store/download/(:num)/(:num)'] = 'StorePayment/download/$1/$2';

/* -------------   Store routes (admin)     -------------------*/
// Store admin routes
$route['admin/store_products'] = 'admin/store_products';
$route['admin/add_store_product'] = 'admin/add_store_product';
$route['admin/save_store_product'] = 'admin/save_store_product';
$route['admin/edit_store_product/(:num)'] = 'admin/edit_store_product/$1';
$route['admin/update_store_product'] = 'admin/update_store_product';
$route['admin/delete_store_product/(:num)'] = 'admin/delete_store_product/$1';
$route['admin/upload_product_files'] = 'admin/upload_product_files';
$route['admin/delete_product_file/(:num)'] = 'admin/delete_product_file/$1';
$route['admin/remove_gallery_image'] = 'admin/remove_gallery_image';

// Store categories admin routes
$route['admin/store_categories'] = 'admin/store_categories';
$route['admin/save_store_category'] = 'admin/save_store_category';
$route['admin/update_store_category/(:num)'] = 'admin/update_store_category/$1';
$route['admin/delete_store_category/(:num)'] = 'admin/delete_store_category/$1';

// Store orders admin routes
$route['admin/store_orders'] = 'admin/store_orders';
$route['admin/get_order_details/(:num)'] = 'admin/get_order_details/$1';
$route['admin/view_order_downloads/(:num)'] = 'admin/view_order_downloads/$1';
$route['admin/view_store_invoice/(:num)'] = 'admin/view_store_invoice/$1';
$route['admin/download_file/(:num)/(:num)'] = 'admin/download_file/$1/$2';

/* -------------   User Dashboard Store routes     -------------------*/
$route['users/purchased-products'] = 'dashboard/purchased_products';
$route['users/download-product/(:num)'] = 'dashboard/download_product/$1';
$route['users/profile'] = 'users/profile';

/* -------------   registration     -------------------*/

$route['register'] = 'auth/register';
$route['check_user_exists'] = 'auth/check_user_exists';
$route['register_user'] = 'auth/register_user';

/* -------------   OTP verification routes     -------------------*/
// Phone OTP routes
$route['auth/send_phone_otp'] = 'auth/send_phone_otp';
$route['auth/verify_phone_otp'] = 'auth/verify_phone_otp';
$route['otp/phone/send'] = 'auth/send_phone_otp';
$route['otp/phone/verify'] = 'auth/verify_phone_otp';

// Email OTP routes
$route['auth/send_email_otp'] = 'auth/send_email_otp';
$route['auth/verify_email_otp'] = 'auth/verify_email_otp';
$route['otp/email/send'] = 'auth/send_email_otp';
$route['otp/email/verify'] = 'auth/verify_email_otp';

// Alternative API-style routes
$route['api/otp/phone/send'] = 'auth/send_phone_otp';
$route['api/otp/phone/verify'] = 'auth/verify_phone_otp';
$route['api/otp/email/send'] = 'auth/send_email_otp';
$route['api/otp/email/verify'] = 'auth/verify_email_otp';

// Settings OTP routes
$route['users/send_phone_otp_settings'] = 'users/send_phone_otp_settings';
$route['users/verify_phone_otp_settings'] = 'users/verify_phone_otp_settings';

/* -------------   login     -------------------*/
$route['admin/dashboard'] = 'dashboard/admin_dashboard';
$route['users/dashboard'] = 'dashboard/user_dashboard';

/* -------------   admin login     -------------------*/

$route['admin/admin_page2'] = 'admin/admin_page2';
$route['admin/users'] = 'admin/users';
$route['admin/startnew'] = 'admin/start_new_project';
$route['admin/start_new_project'] = 'admin/start_new_project';
$route['admin/save_project_order'] = 'admin/save_project_order';
$route['admin/activeprojects'] = 'admin/active_projects';
$route['admin/competed_projects'] = 'admin/competed_projects';
$route['admin/hold_projects'] = 'admin/hold_projects';
$route['upload_banner'] = 'ImageController/upload_image';
$route['save-image'] = 'ImageController/save_image';
$route['admin/faq'] = 'admin/faq';
$route['admin/testimonials'] = 'admin/testimonials';
$route['admin/header'] = 'admin/header';
$route['admin/portfolio_projects'] = 'admin/portfolio_projects';
$route['admin/add_portfolio_project'] = 'admin/add_portfolio_project';
$route['admin/edit_portfolio_project/(:num)'] = 'admin/edit_portfolio_project/$1';
$route['admin/delete_portfolio_project/(:num)'] = 'admin/delete_portfolio_project/$1';
$route['admin/footeradd'] = 'admin/footer_add';
$route['admin/jsonadd'] = 'admin/json_add';
// Sitemap management routes
$route['admin/sitemap'] = 'admin/sitemap';
$route['admin/save_sitemap'] = 'admin/save_sitemap';
$route['admin/regenerate_blog_sitemap'] = 'admin/regenerate_blog_sitemap';
$route['admin/regenerate_product_sitemap'] = 'admin/regenerate_product_sitemap';

// Robots.txt management routes
$route['admin/robots'] = 'admin/robots';
$route['admin/save_robots'] = 'admin/save_robots';
$route['admin/see_all_messages'] = 'admin/see_all_messages';
$route['admin/see_all_new_messages'] = 'admin/see_all_new_messages';
$route['admin/see_all_seen_messages'] = 'admin/see_all_seen_messages';
$route['admin/see_all_unseen_messages'] = 'admin/see_all_unseen_messages';
$route['admin/delete_message_send_by_admin'] = 'admin/delete_message_send_by_admin';
$route['admin/general_setting_admin'] = 'admin/general_setting_admin';
$route['admin/add_admin_view'] = 'admin/add_admin_view';
$route['admin/add_employee'] = 'admin/add_employee_view';
$route['admin/email_testing'] = 'admin/email_testing';
$route['admin/send_template_test_email'] = 'admin/send_template_test_email';
$route['admin/test_email_config'] = 'admin/test_email_config';


/* ------------- get pending offline payments -------------------*/
$route['admin/pending_payments'] = 'Admin/pending_payments';
$route['admin/get_pending_payments'] = 'Admin/get_pending_payments';
$route['admin/approve_payment/(:num)'] = 'Admin/approve_payment/$1';

/* -------------- get reject offline payments ------------------------------*/
$route['admin/rejected_payments'] = 'Admin/rejected_payment';
$route['admin/get_rejected_payments'] = 'Admin/get_rejected_payments';

/* ------------- get success offline payments -------------------*/
$route['admin/success_payments'] = 'Admin/success_payment';
$route['admin/get_success_payments'] = 'Admin/get_success_payments';

/* ------------- offline payment settings -------------------*/
$route['admin/offline_payment_settings'] = 'Admin/offline_payment_settings';
$route['admin/update_offline_payment_settings'] = 'Admin/update_offline_payment_settings';

/* -------------   user login     -------------------*/
$route['users/sendmessage'] = 'users/sendmessage';
$route['Users/delete_message'] = 'Users/delete_message';
$route['Users/adminmessage'] = 'Users/adminmessage';
$route['Users/active_projects'] = 'Users/active_projects';
$route['Users/competed_projects'] = 'Users/competed_projects';
$route['Users/hold_projects'] = 'Users/hold_projects';
$routs['Users/pending_payment'] = 'Users/pending_payment';
$routs['Users/general_setting'] = 'Users/general_setting';

/* -------------- payment pages view ------------------------------*/
$route['payment/online_payment/(:num)'] = 'PaymentController/online_payment/$1';
$route['payment/offline_payment/(:num)'] = 'PaymentController/offline_payment/$1';

/* -------------- offline payment history ------------------------------*/
$route['payment/submit'] = 'PaymentController/submit';

/* -------------- online payment ------------------------------*/


/* -------------- google Login ------------------------------*/
$route['googlelogin'] = 'GoogleLogin/login';
$route['googlelogin/callback'] = 'GoogleLogin/callback';

/* -------------- payment order and verification ------------------------------*/
$route['payment/create_order'] = 'PaymentController/create_order';
$route['payment/verify_payment'] = 'PaymentController/verify_payment';

/* -------------- Cashfree payment routes ------------------------------*/
$route['payment/create_cashfree_order'] = 'PaymentController/create_cashfree_order';
$route['payment/cashfree_callback'] = 'PaymentController/cashfree_callback';
$route['payment/cashfree_webhook'] = 'PaymentController/cashfree_webhook';

/* -------------- DB Monitor routes ------------------------------*/
$route['admin/assign_monitor_url/(:num)'] = 'admin/assign_monitor_url/$1';
$route['admin/get_monitor_url/(:num)']    = 'admin/get_monitor_url/$1';
$route['admin/monitor_proxy/(:num)']      = 'admin/monitor_proxy/$1';
$route['admin/monitor_action/(:num)']     = 'admin/monitor_action/$1';
$route['users/db_monitor'] = 'users/db_monitor';
$route['users/cost_probe']          = 'users/cost_probe';
$route['users/cost_probe_download'] = 'users/cost_probe_download';
$route['users/db_monitor_create_razorpay_order'] = 'users/db_monitor_create_razorpay_order';
$route['users/db_monitor_verify_razorpay']       = 'users/db_monitor_verify_razorpay';
$route['users/db_monitor_create_cashfree_order'] = 'users/db_monitor_create_cashfree_order';
$route['users/db_monitor_cashfree_return']        = 'users/db_monitor_cashfree_return';
$route['payment/db_monitor_cashfree_webhook']    = 'PaymentController/db_monitor_cashfree_webhook';
$route['users/db_monitor_proxy']                 = 'users/db_monitor_proxy';


/* -------------- cron test routes ------------------------------*/
$route['crontest'] = 'CronTest/index';
$route['crontest/run_master_cron'] = 'CronTest/run_master_cron';
$route['crontest/run_birthday_wishes'] = 'CronTest/run_birthday_wishes';
$route['crontest/run_payment_reminders'] = 'CronTest/run_payment_reminders';
$route['crontest/test_birthday_email'] = 'CronTest/test_birthday_email';
$route['crontest/test_payment_reminder'] = 'CronTest/test_payment_reminder';
$route['crontest/send_test_payment_reminder'] = 'CronTest/send_test_payment_reminder';
$route['crontest/send_test_birthday_email'] = 'CronTest/send_test_birthday_email';
$route['crontest/send_test_sms_reminder'] = 'CronTest/send_test_sms_reminder';
$route['crontest/view_log/(:num)'] = 'CronTest/view_log/$1';
$route['crontest/delete_log/(:num)'] = 'CronTest/delete_log/$1';

/* -------------- forgot password routes ------------------------------*/
$route['forgotpassword'] = 'ForgotPassword/index';
$route['forgotpassword/send_otp'] = 'ForgotPassword/send_otp';
$route['forgotpassword/verify'] = 'ForgotPassword/verify';
$route['forgotpassword/verify_otp'] = 'ForgotPassword/verify_otp';
$route['forgotpassword/reset'] = 'ForgotPassword/reset';
$route['forgotpassword/update_password'] = 'ForgotPassword/update_password';



