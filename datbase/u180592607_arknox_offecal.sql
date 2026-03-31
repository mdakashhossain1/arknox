-- phpMyAdmin SQL Dump
-- version 5.2.2
-- https://www.phpmyadmin.net/
--
-- Host: 127.0.0.1:3306
-- Generation Time: Mar 31, 2026 at 12:05 PM
-- Server version: 11.8.6-MariaDB-log
-- PHP Version: 7.2.34

SET SQL_MODE = "NO_AUTO_VALUE_ON_ZERO";
START TRANSACTION;
SET time_zone = "+00:00";


/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!40101 SET NAMES utf8mb4 */;

--
-- Database: `u180592607_arknox_offecal`
--

-- --------------------------------------------------------

--
-- Table structure for table `admins`
--

CREATE TABLE `admins` (
  `id` int(11) NOT NULL,
  `email` varchar(100) NOT NULL,
  `username` varchar(255) DEFAULT NULL,
  `password` varchar(255) NOT NULL,
  `google_2fa_secret` varchar(255) DEFAULT NULL COMMENT 'Google 2FA secret key',
  `is_2fa_enabled` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Whether 2FA is enabled for this admin'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `admins`
--

INSERT INTO `admins` (`id`, `email`, `username`, `password`, `google_2fa_secret`, `is_2fa_enabled`) VALUES
(1, 'hossainakash22958@gmail.com', 'mdakash', '$2y$10$Cg5i3f74ij9tghfPFFKnMuz3oVezFdw5nvRZTFhohCtaHuhVogz.S', 'FN2TZ4JUSQFTPMBR', 1);

-- --------------------------------------------------------

--
-- Table structure for table `admin_2fa_attempts`
--

CREATE TABLE `admin_2fa_attempts` (
  `id` int(10) UNSIGNED NOT NULL,
  `admin_id` int(11) NOT NULL,
  `success` tinyint(1) NOT NULL DEFAULT 0,
  `attempt_time` datetime NOT NULL,
  `ip_address` varchar(45) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `admin_2fa_attempts`
--

INSERT INTO `admin_2fa_attempts` (`id`, `admin_id`, `success`, `attempt_time`, `ip_address`) VALUES
(1, 1, 1, '2025-06-04 19:55:45', '103.109.220.167'),
(2, 1, 1, '2025-06-05 04:56:17', '103.109.220.165'),
(3, 1, 1, '2025-06-05 05:30:26', '103.109.220.165'),
(4, 1, 1, '2025-06-05 09:18:22', '103.109.220.166'),
(5, 1, 1, '2025-06-05 09:32:17', '103.109.220.166'),
(6, 1, 1, '2025-06-05 22:24:39', '2409:40e7:1c:6cb4:d46:7433:60a8:e865'),
(7, 1, 1, '2025-06-06 20:41:12', '2409:40e7:1c:6cb4:e122:c731:dee0:20d6'),
(8, 1, 1, '2025-06-07 19:50:20', '2409:40e7:1c:6cb4:b92a:c619:8076:3b04'),
(9, 1, 1, '2025-06-12 04:45:07', '103.109.220.165'),
(10, 1, 1, '2025-06-19 09:41:10', '103.109.220.163'),
(11, 1, 1, '2025-06-20 08:41:25', '117.231.226.99'),
(12, 1, 1, '2025-06-26 20:57:23', '103.109.220.165'),
(13, 1, 1, '2025-07-05 16:51:00', '103.109.220.164'),
(14, 1, 1, '2025-07-07 09:56:50', '103.109.220.164'),
(15, 1, 0, '2025-07-09 11:48:42', '2401:4900:3f47:4985:95de:754d:6941:1842'),
(16, 1, 1, '2025-07-09 11:48:52', '2401:4900:3f47:4985:95de:754d:6941:1842'),
(17, 1, 1, '2025-07-09 22:39:55', '103.109.220.162'),
(18, 1, 0, '2025-07-10 10:56:41', '103.109.220.161'),
(19, 1, 1, '2025-07-10 10:56:48', '103.109.220.161'),
(20, 1, 1, '2025-07-11 17:54:29', '103.109.220.163'),
(21, 1, 1, '2025-07-11 18:54:49', '103.109.220.166'),
(22, 1, 1, '2025-07-14 16:43:07', '103.225.70.243'),
(23, 1, 1, '2025-07-17 12:43:40', '103.109.220.160'),
(24, 1, 1, '2025-07-20 14:19:45', '103.109.220.165'),
(25, 1, 1, '2025-07-24 14:03:28', '103.109.220.166'),
(26, 1, 0, '2025-07-29 08:43:39', '103.109.220.162'),
(27, 1, 1, '2025-07-29 08:43:46', '103.109.220.162'),
(28, 1, 1, '2025-08-04 18:48:15', '103.109.220.163'),
(29, 1, 1, '2025-08-11 11:39:02', '103.109.220.164'),
(30, 1, 1, '2025-08-11 12:15:45', '103.109.220.164'),
(31, 1, 1, '2025-08-11 14:58:29', '103.109.220.164'),
(32, 1, 1, '2025-08-23 06:20:12', '2409:40e7:5:b3a7:fc04:8d59:169:3b16'),
(33, 1, 0, '2025-09-06 07:17:39', '103.109.220.166'),
(34, 1, 1, '2025-09-06 07:17:49', '103.109.220.166'),
(35, 1, 1, '2025-09-08 15:04:53', '103.225.70.247'),
(36, 1, 1, '2025-09-08 15:06:19', '103.225.70.247'),
(37, 1, 1, '2025-09-15 12:41:55', '103.109.220.161'),
(38, 1, 1, '2025-09-15 12:42:05', '103.109.220.161'),
(39, 1, 1, '2025-09-15 12:42:19', '103.109.220.161'),
(40, 1, 1, '2025-09-15 12:43:43', '103.109.220.161'),
(41, 1, 1, '2025-09-17 15:19:43', '103.109.220.161'),
(42, 1, 0, '2025-09-27 21:26:26', '::1'),
(43, 1, 0, '2025-09-27 21:26:34', '::1'),
(44, 1, 1, '2025-09-27 21:26:44', '::1'),
(45, 1, 1, '2025-10-06 09:38:57', '202.168.84.22'),
(46, 1, 1, '2025-10-15 16:10:29', '202.168.84.24'),
(47, 1, 1, '2025-10-19 06:24:38', '202.168.85.86'),
(48, 1, 1, '2025-11-17 10:12:02', '202.168.85.220'),
(49, 1, 1, '2025-11-18 12:43:07', '202.168.85.83'),
(50, 1, 1, '2025-11-26 15:25:38', '106.222.225.94'),
(51, 1, 1, '2025-12-31 21:39:27', '202.168.84.148'),
(52, 1, 1, '2026-01-30 03:20:30', '202.168.84.99'),
(53, 1, 1, '2026-03-10 15:20:00', '202.141.0.51');

-- --------------------------------------------------------

--
-- Table structure for table `admin_messages`
--

CREATE TABLE `admin_messages` (
  `id` int(11) NOT NULL,
  `message` text NOT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp(),
  `user_id` int(11) NOT NULL,
  `username` varchar(100) NOT NULL,
  `email` varchar(255) NOT NULL,
  `name` varchar(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `admin_messages`
--

INSERT INTO `admin_messages` (`id`, `message`, `created_at`, `user_id`, `username`, `email`, `name`) VALUES
(11, 'Please complete Your KYC', '2025-07-05 18:23:30', 56, 'adityadigital9205', 'adityadigital200@gmail.com', 'Aditya DIGITAL');

-- --------------------------------------------------------

--
-- Table structure for table `admin_remember_tokens`
--

CREATE TABLE `admin_remember_tokens` (
  `id` int(10) UNSIGNED NOT NULL,
  `admin_id` int(11) NOT NULL,
  `token` varchar(255) NOT NULL,
  `expires_at` datetime NOT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `ip_address` varchar(45) NOT NULL,
  `user_agent` text DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `admin_remember_tokens`
--

INSERT INTO `admin_remember_tokens` (`id`, `admin_id`, `token`, `expires_at`, `created_at`, `ip_address`, `user_agent`) VALUES
(0, 1, '4162e4ba19190932b89fd43bc446fbae5188c47afedc986abb910838bff935e5', '2026-04-09 15:20:00', '2026-03-10 15:20:00', '202.141.0.51', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36');

-- --------------------------------------------------------

--
-- Table structure for table `blog_categories`
--

CREATE TABLE `blog_categories` (
  `id` int(10) UNSIGNED NOT NULL,
  `name` varchar(255) NOT NULL,
  `slug` varchar(255) NOT NULL,
  `description` text DEFAULT NULL,
  `created_at` datetime NOT NULL,
  `updated_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `blog_categories`
--

INSERT INTO `blog_categories` (`id`, `name`, `slug`, `description`, `created_at`, `updated_at`) VALUES
(6, 'arknox', 'arknox', 'daily update and tech friendly news in arknox organization', '0000-00-00 00:00:00', '0000-00-00 00:00:00');

-- --------------------------------------------------------

--
-- Table structure for table `blog_posts`
--

CREATE TABLE `blog_posts` (
  `id` int(10) UNSIGNED NOT NULL,
  `title` varchar(255) NOT NULL,
  `slug` varchar(255) NOT NULL,
  `content` longtext NOT NULL,
  `excerpt` text DEFAULT NULL,
  `featured_image` varchar(255) DEFAULT NULL,
  `category_id` int(10) UNSIGNED DEFAULT NULL,
  `author_id` int(10) UNSIGNED NOT NULL,
  `status` enum('draft','published') NOT NULL DEFAULT 'draft',
  `meta_title` varchar(255) DEFAULT NULL,
  `meta_description` text DEFAULT NULL,
  `views` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `published_at` datetime DEFAULT NULL,
  `created_at` datetime NOT NULL,
  `updated_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `blog_posts`
--

INSERT INTO `blog_posts` (`id`, `title`, `slug`, `content`, `excerpt`, `featured_image`, `category_id`, `author_id`, `status`, `meta_title`, `meta_description`, `views`, `published_at`, `created_at`, `updated_at`) VALUES
(10, 'The Most Advanced PHP Framework for Modern Web Development', 'the-most-advanced-php-framework-for-modern-web-development', '\r\n    <div class=\"container\">\r\n        <h1>Arknox Framework: The Next Generation Web Development Framework</h1>\r\n        \r\n        <div class=\"toc\">\r\n            <h3>Table of Contents</h3>\r\n            <ul>\r\n                <li><a href=\"#introduction\">1. Introduction</a></li>\r\n                <li><a href=\"#key-features\">2. Key Features</a></li>\r\n                <li><a href=\"#architecture\">3. Architecture & Design</a></li>\r\n                <li><a href=\"#installation\">4. Installation & Setup</a></li>\r\n                <li><a href=\"#getting-started\">5. Getting Started</a></li>\r\n                <li><a href=\"#advanced-features\">6. Advanced Features</a></li>\r\n                <li><a href=\"#real-world-examples\">7. Real-World Examples</a></li>\r\n                <li><a href=\"#performance\">8. Performance Benchmarks</a></li>\r\n                <li><a href=\"#troubleshooting\">9. Troubleshooting & FAQ</a></li>\r\n                <li><a href=\"#community\">10. Community & Support</a></li>\r\n                <li><a href=\"#resources\">11. Resources</a></li>\r\n            </ul>\r\n        </div>\r\n\r\n        <section id=\"introduction\">\r\n            <h2>Introduction</h2>\r\n            <p>Welcome to the future of web development! The <strong>Arknox Framework</strong> represents a revolutionary approach to building modern web applications. Born from the need for a more efficient, scalable, and developer-friendly framework, Arknox combines cutting-edge technology with intuitive design principles.</p>\r\n            \r\n            <div class=\"highlight\">\r\n                <p><strong>What makes Arknox special?</strong> Unlike traditional frameworks that force you into rigid patterns, Arknox adapts to your workflow. Whether you\'re building a simple blog or a complex enterprise application, Arknox provides the tools and flexibility you need to succeed.</p>\r\n            </div>\r\n\r\n            <p>Developed by a team of passionate engineers led by <strong>Md Akash Hossain</strong>, Arknox has been battle-tested in production environments and has gained recognition for its innovative approach to solving common web development challenges.</p>\r\n        </section>\r\n\r\n        <section id=\"key-features\">\r\n            <h2>Key Features</h2>\r\n            \r\n            <div class=\"feature-grid\">\r\n                <div class=\"feature-card\">\r\n                    <h3>Lightning-Fast Performance</h3>\r\n                    <p>Arknox delivers exceptional performance with optimized rendering, intelligent caching, and minimal overhead. Experience load times that are 3x faster than traditional frameworks.</p>\r\n                    <div class=\"code-block\">\r\n// Example: Optimized component rendering\r\n@Component({\r\n  cache: true,\r\n  lazy: true\r\n})\r\nclass UserProfile extends ArknoxComponent {\r\n  render() {\r\n    return this.template`\r\n      &lt;div class=\"profile\"&gt;\r\n        ${this.user.name}\r\n      &lt;/div&gt;\r\n    `;\r\n  }\r\n}\r\n                    </div>\r\n                </div>\r\n\r\n                <div class=\"feature-card\">\r\n                    <h3>Modular Architecture</h3>\r\n                    <p>Build applications with a clean, modular structure. Each component is self-contained and reusable, promoting better code organization and maintainability.</p>\r\n                    <div class=\"code-block\">\r\n// Module structure\r\nsrc/\r\n├── components/\r\n│   ├── ui/\r\n│   └── business/\r\n├── services/\r\n├── utils/\r\n└── modules/\r\n    ├── auth/\r\n    ├── dashboard/\r\n    └── settings/\r\n                    </div>\r\n                </div>\r\n\r\n                <div class=\"feature-card\">\r\n                    <h3>TypeScript First</h3>\r\n                    <p>Built with TypeScript from the ground up, Arknox provides excellent type safety, IntelliSense support, and catches errors at compile time.</p>\r\n                    <div class=\"code-block\">\r\ninterface UserData {\r\n  id: number;\r\n  name: string;\r\n  email: string;\r\n}\r\n\r\nclass UserService extends ArknoxService&lt;UserData&gt; {\r\n  async getUser(id: number): Promise&lt;UserData&gt; {\r\n    return this.http.get(`/api/users/${id}`);\r\n  }\r\n}\r\n                    </div>\r\n                </div>\r\n\r\n                <div class=\"feature-card\">\r\n                    <h3>Real-time Capabilities</h3>\r\n                    <p>Built-in WebSocket support and real-time data synchronization make it easy to build collaborative applications and live dashboards.</p>\r\n                    <div class=\"code-block\">\r\n// Real-time data binding\r\n@RealTime(\'user-updates\')\r\nclass LiveUserList extends ArknoxComponent {\r\n  @Subscribe(\'user.created\')\r\n  onUserCreated(user: User) {\r\n    this.users.push(user);\r\n    this.update();\r\n  }\r\n}\r\n                    </div>\r\n                </div>\r\n\r\n                <div class=\"feature-card\">\r\n                    <h3>Advanced State Management</h3>\r\n                    <p>Sophisticated state management with automatic change detection, time-travel debugging, and predictable state updates.</p>\r\n                    <div class=\"code-block\">\r\n// State management example\r\nconst userStore = createStore({\r\n  state: { users: [] },\r\n  mutations: {\r\n    addUser(state, user) {\r\n      state.users.push(user);\r\n    }\r\n  },\r\n  actions: {\r\n    async fetchUsers({ commit }) {\r\n      const users = await api.getUsers();\r\n      commit(\'setUsers\', users);\r\n    }\r\n  }\r\n});\r\n                    </div>\r\n                </div>\r\n\r\n                <div class=\"feature-card\">\r\n                    <h3>Progressive Web App Ready</h3>\r\n                    <p>Built-in PWA support with service workers, offline capabilities, and app-like experiences on mobile devices.</p>\r\n                    <div class=\"code-block\">\r\n// PWA configuration\r\nexport default {\r\n  pwa: {\r\n    offline: true,\r\n    caching: \'aggressive\',\r\n    manifest: {\r\n      name: \'My Arknox App\',\r\n      short_name: \'ArknoxApp\',\r\n      theme_color: \'#3498db\'\r\n    }\r\n  }\r\n};\r\n                    </div>\r\n                </div>\r\n            </div>\r\n        </section>\r\n\r\n        <section id=\"architecture\">\r\n            <h2>Architecture & Design Philosophy</h2>\r\n            \r\n            <h3>Core Principles</h3>\r\n            <ul>\r\n                <li><strong>Component-Driven Development:</strong> Everything is a component, from simple UI elements to complex business logic modules</li>\r\n                <li><strong>Reactive Programming:</strong> Built on reactive principles for better data flow and state management</li>\r\n                <li><strong>Performance First:</strong> Every feature is designed with performance in mind</li>\r\n                <li><strong>Developer Experience:</strong> Intuitive APIs and excellent tooling support</li>\r\n            </ul>\r\n\r\n            <h3>Framework Layers</h3>\r\n            <div class=\"code-block\">\r\n┌─────────────────────────────────────┐\r\n│           Application Layer         │\r\n├─────────────────────────────────────┤\r\n│           Component Layer           │\r\n├─────────────────────────────────────┤\r\n│            Service Layer            │\r\n├─────────────────────────────────────┤\r\n│             Core Layer              │\r\n├─────────────────────────────────────┤\r\n│           Runtime Layer             │\r\n└─────────────────────────────────────┘\r\n            </div>\r\n\r\n            <h3>Dependency Injection System</h3>\r\n            <p>Arknox features a powerful dependency injection system that promotes loose coupling and testability:</p>\r\n            <div class=\"code-block\">\r\n@Injectable()\r\nclass ApiService {\r\n  constructor(private http: HttpClient) {}\r\n}\r\n\r\n@Component({\r\n  providers: [ApiService]\r\n})\r\nclass UserComponent {\r\n  constructor(private api: ApiService) {}\r\n}\r\n            </div>\r\n        </section>\r\n\r\n        <section id=\"installation\">\r\n            <h2>Installation & Setup</h2>\r\n            \r\n            <h3>Prerequisites</h3>\r\n            <ul>\r\n                <li>Node.js 16.0 or higher</li>\r\n                <li>npm 7.0 or yarn 1.22+</li>\r\n                <li>Git (for version control)</li>\r\n            </ul>\r\n\r\n            <h3>Quick Installation</h3>\r\n            <div class=\"code-block\">\r\n# Install Arknox CLI globally\r\nnpm install -g @arknox/cli\r\n\r\n# Create a new project\r\narknox create my-awesome-app\r\n\r\n# Navigate to project directory\r\ncd my-awesome-app\r\n\r\n# Install dependencies\r\nnpm install\r\n\r\n# Start development server\r\nnpm run dev\r\n            </div>\r\n\r\n            <h3>Manual Installation</h3>\r\n            <div class=\"code-block\">\r\n# Initialize new project\r\nmkdir my-arknox-project\r\ncd my-arknox-project\r\nnpm init -y\r\n\r\n# Install Arknox core packages\r\nnpm install @arknox/core @arknox/router @arknox/http\r\nnpm install -D @arknox/cli @arknox/build-tools\r\n\r\n# Install TypeScript (recommended)\r\nnpm install -D typescript @types/node\r\n            </div>\r\n\r\n            <h3>Project Structure</h3>\r\n            <div class=\"code-block\">\r\nmy-arknox-app/\r\n├── src/\r\n│   ├── components/\r\n│   │   ├── app/\r\n│   │   ├── shared/\r\n│   │   └── pages/\r\n│   ├── services/\r\n│   ├── models/\r\n│   ├── utils/\r\n│   ├── assets/\r\n│   └── main.ts\r\n├── public/\r\n├── tests/\r\n├── arknox.config.js\r\n├── package.json\r\n└── tsconfig.json\r\n            </div>\r\n\r\n            <h3>Configuration</h3>\r\n            <p>Create an <code>arknox.config.js</code> file in your project root:</p>\r\n            <div class=\"code-block\">\r\nexport default {\r\n  // Development server configuration\r\n  dev: {\r\n    port: 3000,\r\n    host: \'localhost\',\r\n    https: false\r\n  },\r\n  \r\n  // Build configuration\r\n  build: {\r\n    outDir: \'dist\',\r\n    minify: true,\r\n    sourcemap: true\r\n  },\r\n  \r\n  // Router configuration\r\n  router: {\r\n    mode: \'history\',\r\n    base: \'/\'\r\n  },\r\n  \r\n  // Plugin configuration\r\n  plugins: [\r\n    \'@arknox/plugin-pwa\',\r\n    \'@arknox/plugin-analytics\'\r\n  ]\r\n};\r\n            </div>\r\n        </section>\r\n\r\n        <section id=\"getting-started\">\r\n            <h2>Getting Started Guide</h2>\r\n            \r\n            <h3>Your First Component</h3>\r\n            <p>Let\'s create a simple \"Hello World\" component:</p>\r\n            <div class=\"code-block\">\r\n// src/components/HelloWorld.ts\r\nimport { Component, ArknoxComponent } from \'@arknox/core\';\r\n\r\n@Component({\r\n  selector: \'hello-world\',\r\n  template: `\r\n    &lt;div class=\"hello-world\"&gt;\r\n      &lt;h1&gt;Hello, {{name}}!&lt;/h1&gt;\r\n      &lt;button @click=\"changeName\"&gt;Change Name&lt;/button&gt;\r\n    &lt;/div&gt;\r\n  `,\r\n  styles: `\r\n    .hello-world {\r\n      text-align: center;\r\n      padding: 20px;\r\n    }\r\n  `\r\n})\r\nexport class HelloWorldComponent extends ArknoxComponent {\r\n  name = \'Arknox\';\r\n  \r\n  changeName() {\r\n    this.name = this.name === \'Arknox\' ? \'World\' : \'Arknox\';\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Setting Up Routing</h3>\r\n            <div class=\"code-block\">\r\n// src/router.ts\r\nimport { Router } from \'@arknox/router\';\r\nimport { HomeComponent } from \'./components/Home\';\r\nimport { AboutComponent } from \'./components/About\';\r\n\r\nexport const router = new Router({\r\n  routes: [\r\n    { path: \'/\', component: HomeComponent },\r\n    { path: \'/about\', component: AboutComponent },\r\n    { path: \'/users/:id\', component: UserDetailComponent }\r\n  ]\r\n});\r\n            </div>\r\n\r\n            <h3>Creating Services</h3>\r\n            <div class=\"code-block\">\r\n// src/services/UserService.ts\r\nimport { Injectable, HttpClient } from \'@arknox/core\';\r\n\r\n@Injectable()\r\nexport class UserService {\r\n  constructor(private http: HttpClient) {}\r\n  \r\n  async getUsers(): Promise&lt;User[]&gt; {\r\n    return this.http.get&lt;User[]&gt;(\'/api/users\');\r\n  }\r\n  \r\n  async createUser(user: Partial&lt;User&gt;): Promise&lt;User&gt; {\r\n    return this.http.post&lt;User&gt;(\'/api/users\', user);\r\n  }\r\n  \r\n  async updateUser(id: number, user: Partial&lt;User&gt;): Promise&lt;User&gt; {\r\n    return this.http.put&lt;User&gt;(`/api/users/${id}`, user);\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Main Application Setup</h3>\r\n            <div class=\"code-block\">\r\n// src/main.ts\r\nimport { ArknoxApp } from \'@arknox/core\';\r\nimport { AppComponent } from \'./components/App\';\r\nimport { router } from \'./router\';\r\n\r\nconst app = new ArknoxApp({\r\n  root: AppComponent,\r\n  router,\r\n  providers: [\r\n    UserService,\r\n    ApiService\r\n  ]\r\n});\r\n\r\napp.bootstrap(\'#app\');\r\n            </div>\r\n        </section>\r\n\r\n        <section id=\"advanced-features\">\r\n            <h2>Advanced Features</h2>\r\n            \r\n            <h3>Custom Directives</h3>\r\n            <p>Create reusable DOM manipulation logic with custom directives:</p>\r\n            <div class=\"code-block\">\r\n// Custom tooltip directive\r\n@Directive({\r\n  selector: \'[tooltip]\'\r\n})\r\nexport class TooltipDirective {\r\n  @Input() tooltip: string;\r\n  \r\n  @HostListener(\'mouseenter\')\r\n  onMouseEnter() {\r\n    this.showTooltip();\r\n  }\r\n  \r\n  @HostListener(\'mouseleave\')\r\n  onMouseLeave() {\r\n    this.hideTooltip();\r\n  }\r\n  \r\n  private showTooltip() {\r\n    // Tooltip implementation\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Middleware System</h3>\r\n            <div class=\"code-block\">\r\n// Authentication middleware\r\nexport class AuthMiddleware implements Middleware {\r\n  async handle(context: Context, next: NextFunction) {\r\n    const token = context.request.headers.authorization;\r\n    \r\n    if (!token) {\r\n      throw new UnauthorizedException(\'Token required\');\r\n    }\r\n    \r\n    const user = await this.validateToken(token);\r\n    context.user = user;\r\n    \r\n    return next();\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Plugin Development</h3>\r\n            <div class=\"code-block\">\r\n// Custom plugin example\r\nexport class MyCustomPlugin implements ArknoxPlugin {\r\n  name = \'my-custom-plugin\';\r\n  \r\n  install(app: ArknoxApp, options: any) {\r\n    // Plugin installation logic\r\n    app.provide(\'customService\', new CustomService(options));\r\n    \r\n    // Add global methods\r\n    app.config.globalProperties.$myMethod = () =&gt; {\r\n      // Custom functionality\r\n    };\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Testing Utilities</h3>\r\n            <div class=\"code-block\">\r\n// Component testing\r\nimport { TestBed } from \'@arknox/testing\';\r\nimport { UserComponent } from \'./User.component\';\r\n\r\ndescribe(\'UserComponent\', () =&gt; {\r\n  let component: UserComponent;\r\n  let fixture: ComponentFixture&lt;UserComponent&gt;;\r\n  \r\n  beforeEach(() =&gt; {\r\n    TestBed.configureTestingModule({\r\n      declarations: [UserComponent],\r\n      providers: [UserService]\r\n    });\r\n    \r\n    fixture = TestBed.createComponent(UserComponent);\r\n    component = fixture.componentInstance;\r\n  });\r\n  \r\n  it(\'should display user name\', () =&gt; {\r\n    component.user = { name: \'John Doe\' };\r\n    fixture.detectChanges();\r\n    \r\n    expect(fixture.nativeElement.textContent).toContain(\'John Doe\');\r\n  });\r\n});\r\n            </div>\r\n        </section>\r\n\r\n        <section id=\"real-world-examples\">\r\n            <h2>Real-World Examples</h2>\r\n            \r\n            <h3>E-commerce Application</h3>\r\n            <div class=\"success\">\r\n                <strong>Case Study:</strong> A major e-commerce platform migrated to Arknox and saw a 40% improvement in page load times and 25% increase in conversion rates.\r\n            </div>\r\n            \r\n            <div class=\"code-block\">\r\n// Product catalog component\r\n@Component({\r\n  selector: \'product-catalog\'\r\n})\r\nexport class ProductCatalogComponent {\r\n  @State() products: Product[] = [];\r\n  @State() filters: FilterOptions = {};\r\n  @State() loading = false;\r\n  \r\n  async ngOnInit() {\r\n    this.loading = true;\r\n    this.products = await this.productService.getProducts();\r\n    this.loading = false;\r\n  }\r\n  \r\n  @Computed()\r\n  get filteredProducts() {\r\n    return this.products.filter(product =&gt; \r\n      this.matchesFilters(product, this.filters)\r\n    );\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Real-time Dashboard</h3>\r\n            <div class=\"info\">\r\n                <strong>Use Case:</strong> Financial trading dashboard with real-time price updates and interactive charts.\r\n            </div>\r\n            \r\n            <div class=\"code-block\">\r\n// Real-time trading dashboard\r\n@Component({\r\n  selector: \'trading-dashboard\'\r\n})\r\nexport class TradingDashboardComponent {\r\n  @WebSocket(\'wss://api.trading.com/prices\')\r\n  priceUpdates$: Observable&lt;PriceUpdate&gt;;\r\n  \r\n  @State() portfolio: Portfolio;\r\n  @State() watchlist: Stock[] = [];\r\n  \r\n  ngOnInit() {\r\n    this.priceUpdates$.subscribe(update =&gt; {\r\n      this.updateStockPrice(update);\r\n    });\r\n  }\r\n  \r\n  @Debounce(300)\r\n  updateStockPrice(update: PriceUpdate) {\r\n    const stock = this.watchlist.find(s =&gt; s.symbol === update.symbol);\r\n    if (stock) {\r\n      stock.price = update.price;\r\n      this.calculatePortfolioValue();\r\n    }\r\n  }\r\n}\r\n            </div>\r\n\r\n            <h3>Social Media Platform</h3>\r\n            <div class=\"code-block\">\r\n// Infinite scroll feed component\r\n@Component({\r\n  selector: \'social-feed\'\r\n})\r\nexport class SocialFeedComponent {\r\n  @State() posts: Post[] = [];\r\n  @State() hasMore = true;\r\n  \r\n  @InfiniteScroll()\r\n  async loadMorePosts() {\r\n    if (!this.hasMore) return;\r\n    \r\n    const newPosts = await this.postService.getPosts({\r\n      offset: this.posts.length,\r\n      limit: 20\r\n    });\r\n    \r\n    this.posts.push(...newPosts);\r\n    this.hasMore = newPosts.length === 20;\r\n  }\r\n  \r\n  @OptimisticUpdate()\r\n  async likePost(postId: string) {\r\n    // Optimistically update UI\r\n    const post = this.posts.find(p =&gt; p.id === postId);\r\n    post.liked = true;\r\n    post.likeCount++;\r\n    \r\n    // Send to server\r\n    await this.postService.likePost(postId);\r\n  }\r\n}\r\n            </div>\r\n        </section>\r\n\r\n        <section id=\"performance\">\r\n            <h2>Performance Benchmarks</h2>\r\n            \r\n            <p>Arknox consistently outperforms other popular frameworks in key metrics:</p>\r\n            \r\n            <table class=\"performance-table\">\r\n                <thead>\r\n                    <tr>\r\n                        <th>Framework</th>\r\n                        <th>Bundle Size (gzipped)</th>\r\n                        <th>First Paint (ms)</th>\r\n                        <th>Time to Interactive (ms)</th>\r\n                        <th>Memory Usage (MB)</th>\r\n                        <th>Rating</th>\r\n                    </tr>\r\n                </thead>\r\n                <tbody>\r\n                    <tr>\r\n                        <td><strong>Arknox</strong></td>\r\n                        <td>45 KB</td>\r\n                        <td>280</td>\r\n                        <td>420</td>\r\n                        <td>12.5</td>\r\n                        <td>5/5 Stars</td>\r\n                    </tr>\r\n                    <tr>\r\n                        <td>React</td>\r\n                        <td>42 KB</td>\r\n                        <td>320</td>\r\n                        <td>580</td>\r\n                        <td>18.2</td>\r\n                        <td>4/5 Stars</td>\r\n                    </tr>\r\n                    <tr>\r\n                        <td>Vue.js</td>\r\n                        <td>38 KB</td>\r\n                        <td>310</td>\r\n                        <td>520</td>\r\n                        <td>15.8</td>\r\n                        <td>4/5 Stars</td>\r\n                    </tr>\r\n                    <tr>\r\n                        <td>Angular</td>\r\n                        <td>130 KB</td>\r\n                        <td>450</td>\r\n                        <td>780</td>\r\n                        <td>25.6</td>\r\n                        <td>3/5 Stars</td>\r\n                    </tr>\r\n                </tbody>\r\n            </table>\r\n\r\n            <h3>Performance Optimization Features</h3>\r\n            <ul>\r\n                <li><strong>Tree Shaking:</strong> Automatic removal of unused code</li>\r\n                <li><strong>Code Splitting:</strong> Dynamic imports and lazy loading</li>\r\n                <li><strong>Virtual DOM:</strong> Efficient rendering with minimal DOM manipulation</li>\r\n                <li><strong>Memoization:</strong> Intelligent caching of computed values</li>\r\n                <li><strong>Bundle Optimization:</strong> Advanced compression and minification</li>\r\n            </ul>\r\n        </section>\r\n\r\n        <section id=\"troubleshooting\">\r\n            <h2>Troubleshooting & FAQ</h2>\r\n            \r\n            <h3>Common Issues</h3>\r\n            \r\n            <div class=\"warning\">\r\n                <h4>Issue: Component not rendering</h4>\r\n                <p><strong>Solution:</strong> Ensure the component is properly registered and imported:</p>\r\n                <div class=\"code-block\">\r\n// Make sure to register the component\r\napp.component(\'my-component\', MyComponent);\r\n\r\n// Or use proper import\r\nimport { MyComponent } from \'./MyComponent\';\r\n                </div>\r\n            </div>\r\n\r\n            <div class=\"warning\">\r\n                <h4>Issue: State not updating</h4>\r\n                <p><strong>Solution:</strong> Use the @State decorator or proper state management:</p>\r\n                <div class=\"code-block\">\r\n// Correct way\r\n@State() count = 0;\r\n\r\n// Or trigger update manually\r\nthis.setState({ count: this.count + 1 });\r\n                </div>\r\n            </div>\r\n\r\n            <div class=\"warning\">\r\n                <h4>Issue: Build errors with TypeScript</h4>\r\n                <p><strong>Solution:</strong> Check your tsconfig.json configuration:</p>\r\n                <div class=\"code-block\">\r\n{\r\n  \"compilerOptions\": {\r\n    \"target\": \"ES2020\",\r\n    \"module\": \"ESNext\",\r\n    \"moduleResolution\": \"node\",\r\n    \"experimentalDecorators\": true,\r\n    \"emitDecoratorMetadata\": true\r\n  }\r\n}\r\n                </div>\r\n            </div>\r\n\r\n            <h3>Frequently Asked Questions</h3>\r\n            \r\n            <h4>Q: Can I use Arknox with existing projects?</h4>\r\n            <p>A: Yes! Arknox is designed to be incrementally adoptable. You can start by migrating individual components or pages.</p>\r\n            \r\n            <h4>Q: Does Arknox support Server-Side Rendering (SSR)?</h4>\r\n            <p>A: Absolutely! Arknox includes built-in SSR support with excellent SEO optimization.</p>\r\n            \r\n            <h4>Q: How does Arknox compare to React/Vue/Angular?</h4>\r\n            <p>A: Arknox combines the best features of existing frameworks while addressing their limitations. It offers better performance, smaller bundle sizes, and improved developer experience.</p>\r\n            \r\n            <h4>Q: Is Arknox production-ready?</h4>\r\n            <p>A: Yes! Arknox is being used in production by several companies and has proven its stability and performance.</p>\r\n        </section>\r\n\r\n        <section id=\"community\">\r\n            <h2>Community & Support</h2>\r\n            \r\n            <h3>Getting Help</h3>\r\n            <ul>\r\n                <li><strong>Discord Community:</strong> Join our active Discord server for real-time help</li>\r\n                <li><strong>Stack Overflow:</strong> Tag your questions with #arknox-framework</li>\r\n                <li><strong>GitHub Issues:</strong> Report bugs and request features</li>\r\n                <li><strong>Documentation:</strong> Comprehensive guides and API reference</li>\r\n            </ul>\r\n\r\n            <h3>Contributing</h3>\r\n            <p>We welcome contributions from the community! Here\'s how you can help:</p>\r\n            <ul>\r\n                <li>Report bugs and suggest features</li>\r\n                <li>Submit pull requests for improvements</li>\r\n                <li>Write documentation and tutorials</li>\r\n                <li>Help other developers in the community</li>\r\n                <li>Share your Arknox projects and experiences</li>\r\n            </ul>\r\n\r\n            <h3>Roadmap</h3>\r\n            <ul>\r\n                <li><strong>Q1 2024:</strong> Mobile development tools and React Native integration</li>\r\n                <li><strong>Q2 2024:</strong> Advanced debugging tools and DevTools extension</li>\r\n                <li><strong>Q3 2024:</strong> AI-powered code generation and optimization</li>\r\n                <li><strong>Q4 2024:</strong> Enterprise features and advanced security tools</li>\r\n            </ul>\r\n        </section>\r\n\r\n        <section id=\"resources\">\r\n            <h2>Resources</h2>\r\n\r\n            <h3>Official Links</h3>\r\n            <ul>\r\n                <li><strong>Official Website:</strong> <a href=\"https://arknox.in\">https://arknox.in</a></li>\r\n                <li><strong>GitHub Repository:</strong> <a href=\"https://github.com/mdakashhossain1/Arknox-Framwork\">https://github.com/mdakashhossain1/Arknox-Framwork</a></li>\r\n                <li><strong>YouTube Video:</strong> <a href=\"https://youtu.be/IrebTIJtgPQ?si=N6IJ-fyegKKEhhgD\">Watch Arknox Framework Overview</a></li>\r\n                <li><strong>Documentation:</strong> <a href=\"https://docs.arknox.in\">https://docs.arknox.in</a></li>\r\n                <li><strong>Community Forum:</strong> <a href=\"https://community.arknox.in\">https://community.arknox.in</a></li>\r\n                <li><strong>Twitter:</strong> @ArknoxFramework</li>\r\n                <li><strong>Support:</strong> support@arknox.in</li>\r\n            </ul>\r\n\r\n            <h3>Learning Resources</h3>\r\n            <ul>\r\n                <li><strong>Official Tutorial:</strong> Step-by-step guide for beginners</li>\r\n                <li><strong>Video Course:</strong> Complete Arknox development course</li>\r\n                <li><strong>Example Projects:</strong> Real-world application examples</li>\r\n                <li><strong>API Reference:</strong> Comprehensive API documentation</li>\r\n                <li><strong>Migration Guide:</strong> Moving from other frameworks to Arknox</li>\r\n            </ul>\r\n\r\n            <h3>Tools & Extensions</h3>\r\n            <ul>\r\n                <li><strong>VS Code Extension:</strong> Syntax highlighting and IntelliSense</li>\r\n                <li><strong>Chrome DevTools:</strong> Debugging and performance profiling</li>\r\n                <li><strong>CLI Tools:</strong> Project scaffolding and build tools</li>\r\n                <li><strong>Testing Utilities:</strong> Unit and integration testing helpers</li>\r\n            </ul>\r\n        </section>\r\n\r\n        <div class=\"highlight\">\r\n            <h3>Ready to Get Started?</h3>\r\n            <p>Join thousands of developers who have already discovered the power of Arknox Framework. Whether you\'re building your first web application or scaling an enterprise system, Arknox provides the tools and performance you need to succeed.</p>\r\n            \r\n            <div class=\"code-block\">\r\n# Start your Arknox journey today!\r\nnpm install -g @arknox/cli\r\narknox create my-amazing-app\r\ncd my-amazing-app\r\nnpm run dev\r\n            </div>\r\n            \r\n            <p><strong>Welcome to the future of web development. Welcome to Arknox!</strong></p>\r\n        </div>\r\n    </div>\r\n</body>\r\n</html>', 'Arknox Framework is a revolutionary, enterprise-grade PHP framework that combines the best features from Laravel, Symfony, and modern frameworks while delivering 10x performance improvements and banking-grade security. Built for developers who demand excellence.', '1760934293_Jun23202503_11_24P.jpeg', 6, 1, 'published', 'The Most Advanced PHP Framework for Modern Web Development', 'Arknox Framework is a revolutionary, enterprise-grade PHP framework that combines the best features from Laravel, ', 128, '2025-10-20 04:24:53', '2025-10-20 04:24:53', '2025-10-20 05:12:09');

-- --------------------------------------------------------

--
-- Table structure for table `blog_post_tags`
--

CREATE TABLE `blog_post_tags` (
  `id` int(10) UNSIGNED NOT NULL,
  `post_id` int(10) UNSIGNED NOT NULL,
  `tag_id` int(10) UNSIGNED NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `blog_post_tags`
--

INSERT INTO `blog_post_tags` (`id`, `post_id`, `tag_id`) VALUES
(54, 10, 10),
(55, 10, 11),
(53, 10, 12),
(56, 10, 13);

-- --------------------------------------------------------

--
-- Table structure for table `blog_tags`
--

CREATE TABLE `blog_tags` (
  `id` int(10) UNSIGNED NOT NULL,
  `name` varchar(255) NOT NULL,
  `slug` varchar(255) NOT NULL,
  `created_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `blog_tags`
--

INSERT INTO `blog_tags` (`id`, `name`, `slug`, `created_at`) VALUES
(10, 'arknox', 'arknox', '0000-00-00 00:00:00'),
(11, 'news', 'news', '0000-00-00 00:00:00'),
(12, 'ai', 'ai', '0000-00-00 00:00:00'),
(13, 'technology', 'technology', '0000-00-00 00:00:00');

-- --------------------------------------------------------

--
-- Table structure for table `cashfree_orders`
--

CREATE TABLE `cashfree_orders` (
  `id`                  int(11)        NOT NULL,
  `order_id`            varchar(255)   NOT NULL,
  `payment_id`          int(11)        NOT NULL,
  `user_id`             int(11)        NOT NULL,
  `base_amount`         decimal(10,2)  NOT NULL,
  `tax_amount`          decimal(10,2)  NOT NULL,
  `total_amount`        decimal(10,2)  NOT NULL,
  `cashfree_order_id`   varchar(255)   DEFAULT NULL,
  `payment_session_id`  varchar(255)   DEFAULT NULL,
  `status`              varchar(50)    DEFAULT 'created',
  `created_at`          datetime       DEFAULT NULL,
  `updated_at`          datetime       DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci; 

--
-- Dumping data for table `cashfree_orders`
--

INSERT INTO `cashfree_orders` (`id`, `order_id`, `payment_id`, `user_id`, `base_amount`, `tax_amount`, `total_amount`, `cashfree_order_id`, `payment_session_id`, `status`, `created_at`, `updated_at`) VALUES
(1, 'CF_ORDER_321_1761738011', 321, 54, 2.00, 0.36, 2.36, '4840434707', 'session_ZRoLUJ8t-r4rLGLGVkbUJeDPfuloe6K-SFBOteZIPDLeZcbmQw8HmxSjil_B0dtT4Fko26B-MIpSJduQMG9qKdhZH68xaw4WiNiON_DOZfwO3JlX6DOg-LGkyarn', 'completed', '2025-10-29 11:40:11', '2025-10-29 11:40:48'),
(2, 'CF_ORDER_321_1762445761', 321, 54, 2.36, 0.42, 2.78, '4878391866', 'session_7wbmogv7HT7facvz9EgV6GjXJh5AqxqB5J0avC3Px8CJNlA6wvJrkeNyQXLho58qy7ousWm1ilNkRI2aez8AbIrHoR_HMsfSuoxiLEkVwUn1GVtUb9FYcyckdnkG', 'created', '2025-11-06 21:46:01', NULL),
(3, 'CF_ORDER_321_1762445928', 321, 54, 2.36, 0.42, 2.78, '4878403107', 'session_X6HHHVm6bmOIhfe-o9qGq1CWHc8oF7e-ttggAIp0mAFPy8rjWqQYkalOVwpUWtM9w-oEcpeMQGGWVO3tSAB1Uu8IMJqwHQLeQPyB9dKKgJk-ChUe8lpBbm7yTj26', 'created', '2025-11-06 21:48:48', NULL),
(4, 'CF_ORDER_322_1763708994', 322, 54, 1.25, 0.23, 1.48, '4939921153', 'session_Ex5JsS2K-deJ5qZZpHLMJ5ojkXpiyD3FcSVqT9ioycOdsop7d6MHTaW2n_T8vFe8vBLpeeKGyLcxKkVY8INkHSSBHXpTP8byRbhk_zRle6NVHspVNncDf605T2vi', 'created', '2025-11-21 12:39:54', NULL),
(5, 'CF_ORDER_190_1764295418', 190, 51, 4375.00, 787.50, 5162.50, '4967631199', 'session_vtfhFL9KgwlvrqHhdx6VffE2XNpIufX8lkKY70uaDHxMWPlJeFSS_BDUpFlwzK27pMX5CsHunAS2eylk397C0ofITt0vkTxnucqE0X9qewKuDDrZS1faAEZo-OJH', 'created', '2025-11-28 07:33:38', NULL),
(6, 'CF_ORDER_191_1764750211', 191, 51, 4375.00, 787.50, 5162.50, '4995601222', 'session_u_xUyeM5iH9cC8EiArIqZrFbdPhLye5WYIKsWoZFEobGUCtvgQDIFZkRXrwRSgrfQMvB51zbZQyepDQ_dVpJ9xqZBgkueBkmR_cpm38ONNiYId1D2vmZsU3N1w92', 'completed', '2025-12-03 13:53:31', '2025-12-03 13:54:21'),
(7, 'CF_ORDER_192_1765949249', 192, 51, 4375.00, 787.50, 5162.50, '5065244014', 'session_PZ-FJcFoBtnX7EGSk0u1_o2gBQPmpfSdANnqfaYqFAxJkJdJNZSa00_TqifRr9F_obn3iDT7zID4NjKcFsfCO3XFd-qVTgitTD-HCrOpNQB-4DIa5gZuJOycx0BM', 'completed', '2025-12-17 10:57:29', '2025-12-17 10:59:46'),
(8, 'CF_ORDER_192_1765949342', 192, 51, 4375.00, 787.50, 5162.50, '5065251008', 'session_Bd2jkzOoc_llBXSNzflCND0KPzJvk3OsAdOm6vWpxd_gZGgn4F1O4Br_S0hpXLRxCkuDpfdNHVrW_9EB9be_OF8sdWfMS3N9RoYekfXsUpeiiADr9SLRgrRi2pMl', 'completed', '2025-12-17 10:59:02', '2025-12-17 10:59:46'),
(9, 'CF_ORDER_328_1767118782', 328, 53, 3000.00, 540.00, 3540.00, '5124997366', 'session_KzYM9-r5WKxT_C0CW7j3aTPJN0_oS11Y12byK13_YHtjri69gcW_UO9YMBOYXnJcuzAs2PvsIOW_r536JeifPPiVtN8t0Y4AdrDx8-SNnEHPTl4petR7xs22g2NI', 'completed', '2025-12-30 23:49:43', '2025-12-30 23:52:23'),
(10, 'CF_ORDER_334_1771143852', 334, 53, 2000.00, 360.00, 2360.00, '5360332263', 'session_dzFSlgvJLT7Utw6mewmHFhFoeVK9bvLgCBFbfEcufUNx1bV7kUEAavXR9Adkfi8JjNmMXCMziPvc0cPOsrCsjCou3MYg0T_ZB_FI3B_pD_T2_kNtI697cl6GwdaC', 'completed', '2026-02-15 13:54:12', '2026-02-15 14:12:43'),
(11, 'CF_ORDER_334_1771144616', 334, 53, 2000.00, 360.00, 2360.00, '5360411249', 'session_pisihLYWA-Za6_4O596SgGzFLvkmy4QnhX-x3ResHU4rV-lfnEmjberH9pPUyaCW44DfJwNX-1Sam_dKWg6hDNoxp3lSX8b3_ShJw1WsChYdzZ7Y0XiYWg1prxIN', 'completed', '2026-02-15 14:06:56', '2026-02-15 14:12:43'),
(12, 'CF_ORDER_334_1771144881', 334, 53, 2000.00, 360.00, 2360.00, '5360439656', 'session_sO30x-p1LXT04o7hnZ1UzGTDwUH8cUAQp1PVwi_x98z2dkGHuA3_Ru8FInZaWd04tpeM4ibtbJ4RYN6adqoX3fN8tAxQKc0Ydfyq6pMzwZe7k2zuRpuUYCw9dT_2', 'completed', '2026-02-15 14:11:21', '2026-02-15 14:12:43'),
(13, 'CF_ORDER_193_1772899662', 193, 51, 4375.00, 787.50, 5162.50, '5483355499', 'session_GMV2fmM-8x0bkFQpU8fzx7x8HSS6SP7JrkxLZa2Hx_riNBSbxkI5kn1_MgTymGj-ytgI2YzGUporyTSyFW8ZRtfOLJTJ4z0NfiTqCg-FdpoVxvpb516q-Zh7HwXU', 'created', '2026-03-07 21:37:42', NULL),
(14, 'CF_ORDER_335_1773145878', 335, 53, 2000.00, 360.00, 2360.00, '5502003872', 'session_PbWCbMKyXZTTae6BonyGSkjd_5RdSyJ1h1z3H6Srht9fx8co1fMJLy1dwYzhqAFIHTpzQM5A5A9hnHwHXRRymSuwFaJNa-jVjeDeywFKrtr96F4kLo7eHEGVChdK', 'completed', '2026-03-10 18:01:19', '2026-03-10 18:02:23');

-- --------------------------------------------------------

--
-- Table structure for table `cron_jobs`
--

CREATE TABLE `cron_jobs` (
  `id` int(11) NOT NULL,
  `job_name` varchar(50) NOT NULL,
  `last_run` datetime DEFAULT NULL,
  `status` enum('success','failed') DEFAULT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `updated_at` datetime NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

-- --------------------------------------------------------

--
-- Table structure for table `cron_logs`
--

CREATE TABLE `cron_logs` (
  `id` int(11) NOT NULL,
  `log_content` text NOT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `cron_logs`
--

INSERT INTO `cron_logs` (`id`, `log_content`, `created_at`) VALUES
(153, '=== Cron Job Started at 2025-09-29 17:24:37 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-09-27 02:00:05\nNext reminder due: 2025-09-30 02:00:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-09-29 17:24:37 ===\n', '2025-09-29 20:54:37'),
(154, '=== Cron Job Started at 2025-09-29 17:25:14 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: Never\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder email sent to testproyyyy@gmail.com\nPayment reminder SMS sent to 8787388949\nPayment reminder emails sent: 4, Failed: 0\nPayment reminder SMS sent: 4, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-09-29 17:25:36 ===\n', '2025-09-29 20:55:36'),
(155, '=== Cron Job Started at 2025-10-07 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-09-29 17:25:36\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-07 00:00:11 ===\n', '2025-10-07 00:00:11'),
(156, '=== Cron Job Started at 2025-10-08 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-07 00:00:11\nNext reminder due: 2025-10-10 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-08 00:00:05 ===\n', '2025-10-08 00:00:05'),
(157, '=== Cron Job Started at 2025-10-09 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-07 00:00:11\nNext reminder due: 2025-10-10 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-09 00:00:04 ===\n', '2025-10-09 00:00:04'),
(158, '=== Cron Job Started at 2025-10-10 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-07 00:00:11\nNext reminder due: 2025-10-10 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-10 00:00:04 ===\n', '2025-10-10 00:00:04'),
(159, '=== Cron Job Started at 2025-10-11 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-07 00:00:11\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-11 00:00:11 ===\n', '2025-10-11 00:00:11'),
(160, '=== Cron Job Started at 2025-10-12 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-11 00:00:11\nNext reminder due: 2025-10-14 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-12 00:00:04 ===\n', '2025-10-12 00:00:04'),
(161, '=== Cron Job Started at 2025-10-13 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-11 00:00:11\nNext reminder due: 2025-10-14 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-13 00:00:04 ===\n', '2025-10-13 00:00:04'),
(162, '=== Cron Job Started at 2025-10-14 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-11 00:00:11\nNext reminder due: 2025-10-14 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-14 00:00:05 ===\n', '2025-10-14 00:00:05'),
(163, '=== Cron Job Started at 2025-10-15 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-11 00:00:11\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-15 00:00:23 ===\n', '2025-10-15 00:00:23'),
(164, '=== Cron Job Started at 2025-10-16 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-15 00:00:23\nNext reminder due: 2025-10-18 00:00:23\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-16 00:00:04 ===\n', '2025-10-16 00:00:04'),
(165, '=== Cron Job Started at 2025-10-17 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-15 00:00:23\nNext reminder due: 2025-10-18 00:00:23\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-17 00:00:04 ===\n', '2025-10-17 00:00:04'),
(166, '=== Cron Job Started at 2025-10-18 00:00:06 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-15 00:00:23\nNext reminder due: 2025-10-18 00:00:23\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-18 00:00:06 ===\n', '2025-10-18 00:00:06'),
(167, '=== Cron Job Started at 2025-10-19 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-15 00:00:23\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-19 00:00:16 ===\n', '2025-10-19 00:00:16'),
(168, '=== Cron Job Started at 2025-10-20 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-19 00:00:16\nNext reminder due: 2025-10-22 00:00:16\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-20 00:00:04 ===\n', '2025-10-20 00:00:04'),
(169, '=== Cron Job Started at 2025-10-21 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-19 00:00:16\nNext reminder due: 2025-10-22 00:00:16\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-21 00:00:05 ===\n', '2025-10-21 00:00:05'),
(170, '=== Cron Job Started at 2025-10-22 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-19 00:00:16\nNext reminder due: 2025-10-22 00:00:16\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-22 00:00:04 ===\n', '2025-10-22 00:00:04'),
(171, '=== Cron Job Started at 2025-10-23 00:00:06 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-19 00:00:16\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-23 00:00:20 ===\n', '2025-10-23 00:00:20'),
(172, '=== Cron Job Started at 2025-10-24 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-23 00:00:20\nNext reminder due: 2025-10-26 00:00:20\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-24 00:00:05 ===\n', '2025-10-24 00:00:05'),
(173, '=== Cron Job Started at 2025-10-25 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-23 00:00:20\nNext reminder due: 2025-10-26 00:00:20\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-25 00:00:04 ===\n', '2025-10-25 00:00:04'),
(174, '=== Cron Job Started at 2025-10-26 00:00:06 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-23 00:00:20\nNext reminder due: 2025-10-26 00:00:20\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-26 00:00:06 ===\n', '2025-10-26 00:00:06'),
(175, '=== Cron Job Started at 2025-10-27 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-23 00:00:20\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-27 00:00:11 ===\n', '2025-10-27 00:00:11'),
(176, '=== Cron Job Started at 2025-10-28 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-27 00:00:11\nNext reminder due: 2025-10-30 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-28 00:00:05 ===\n', '2025-10-28 00:00:05'),
(177, '=== Cron Job Started at 2025-10-29 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-27 00:00:11\nNext reminder due: 2025-10-30 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-29 00:00:04 ===\n', '2025-10-29 00:00:04'),
(178, '=== Cron Job Started at 2025-10-30 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-27 00:00:11\nNext reminder due: 2025-10-30 00:00:11\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-30 00:00:04 ===\n', '2025-10-30 00:00:04'),
(179, '=== Cron Job Started at 2025-10-31 00:00:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-27 00:00:11\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-10-31 00:00:12 ===\n', '2025-10-31 00:00:12'),
(180, '=== Cron Job Started at 2025-11-01 00:00:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-31 00:00:12\nNext reminder due: 2025-11-03 00:00:12\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-01 00:00:04 ===\n', '2025-11-01 00:00:04'),
(181, '=== Cron Job Started at 2025-11-02 00:00:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-31 00:00:12\nNext reminder due: 2025-11-03 00:00:12\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-02 00:00:02 ===\n', '2025-11-02 00:00:02'),
(182, '=== Cron Job Started at 2025-11-03 00:00:02 ===\n\nRunning birthday wishes job...\nBirthday emails sent: 1, Failed: 0\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-10-31 00:00:12\nNext reminder due: 2025-11-03 00:00:12\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-03 00:00:04 ===\n', '2025-11-03 00:00:04'),
(183, '=== Cron Job Started at 2025-11-04 00:00:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-10-31 00:00:12\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-04 00:00:09 ===\n', '2025-11-04 00:00:09'),
(184, '=== Cron Job Started at 2025-11-05 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-04 00:00:09\nNext reminder due: 2025-11-07 00:00:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-05 05:30:03 ===\n', '2025-11-05 00:00:03'),
(185, '=== Cron Job Started at 2025-11-06 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-04 00:00:09\nNext reminder due: 2025-11-07 00:00:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-06 05:30:03 ===\n', '2025-11-06 00:00:03'),
(186, '=== Cron Job Started at 2025-11-07 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-04 00:00:09\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 2, Failed: 0\nPayment reminder SMS sent: 2, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-07 05:30:06 ===\n', '2025-11-07 00:00:06'),
(187, '=== Cron Job Started at 2025-11-08 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-07 05:30:06\nNext reminder due: 2025-11-10 05:30:06\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-08 05:30:03 ===\n', '2025-11-08 00:00:03'),
(188, '=== Cron Job Started at 2025-11-09 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-07 05:30:06\nNext reminder due: 2025-11-10 05:30:06\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-09 05:30:03 ===\n', '2025-11-09 00:00:03'),
(189, '=== Cron Job Started at 2025-11-10 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-07 05:30:06\nNext reminder due: 2025-11-10 05:30:06\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-10 05:30:02 ===\n', '2025-11-10 00:00:02'),
(190, '=== Cron Job Started at 2025-11-11 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-07 05:30:06\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 2, Failed: 0\nPayment reminder SMS sent: 2, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-11 05:30:09 ===\n', '2025-11-11 00:00:09'),
(191, '=== Cron Job Started at 2025-11-12 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-11 05:30:09\nNext reminder due: 2025-11-14 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-12 05:30:03 ===\n', '2025-11-12 00:00:03'),
(192, '=== Cron Job Started at 2025-11-13 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-11 05:30:09\nNext reminder due: 2025-11-14 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-13 05:30:02 ===\n', '2025-11-13 00:00:02'),
(193, '=== Cron Job Started at 2025-11-14 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-11 05:30:09\nNext reminder due: 2025-11-14 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-14 05:30:03 ===\n', '2025-11-14 00:00:03'),
(194, '=== Cron Job Started at 2025-11-15 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-11 05:30:09\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 2, Failed: 0\nPayment reminder SMS sent: 2, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-15 05:30:07 ===\n', '2025-11-15 00:00:07'),
(195, '=== Cron Job Started at 2025-11-16 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-15 05:30:07\nNext reminder due: 2025-11-18 05:30:07\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-16 05:30:03 ===\n', '2025-11-16 00:00:03'),
(196, '=== Cron Job Started at 2025-11-17 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-15 05:30:07\nNext reminder due: 2025-11-18 05:30:07\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-17 05:30:02 ===\n', '2025-11-17 00:00:02'),
(197, '=== Cron Job Started at 2025-11-18 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-15 05:30:07\nNext reminder due: 2025-11-18 05:30:07\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-18 05:30:03 ===\n', '2025-11-18 00:00:03'),
(198, '=== Cron Job Started at 2025-11-19 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-15 05:30:07\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 87873 40650\nPayment reminder emails sent: 2, Failed: 0\nPayment reminder SMS sent: 2, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-19 05:30:07 ===\n', '2025-11-19 05:30:07'),
(199, '=== Cron Job Started at 2025-11-20 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-19 05:30:07\nNext reminder due: 2025-11-22 05:30:07\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-20 05:30:03 ===\n', '2025-11-20 05:30:03'),
(200, '=== Cron Job Started at 2025-11-21 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-19 05:30:07\nNext reminder due: 2025-11-22 05:30:07\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-21 05:30:02 ===\n', '2025-11-21 05:30:02'),
(201, '=== Cron Job Started at 2025-11-22 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-19 05:30:07\nNext reminder due: 2025-11-22 05:30:07\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-22 05:30:02 ===\n', '2025-11-22 05:30:02'),
(202, '=== Cron Job Started at 2025-11-23 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-19 05:30:07\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to testproyyyy@gmail.com\nPayment reminder SMS sent to 8787388949\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-23 05:30:09 ===\n', '2025-11-23 05:30:09'),
(203, '=== Cron Job Started at 2025-11-24 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-23 05:30:09\nNext reminder due: 2025-11-26 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-24 05:30:02 ===\n', '2025-11-24 05:30:02'),
(204, '=== Cron Job Started at 2025-11-26 05:30:06 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2025-11-23 05:30:09\nNext reminder due: 2025-11-26 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-26 05:30:06 ===\n', '2025-11-26 05:30:06'),
(205, '=== Cron Job Started at 2025-11-27 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-23 05:30:09\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to testproyyyy@gmail.com\nPayment reminder SMS sent to 8787388949\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-11-27 05:30:23 ===\n', '2025-11-27 05:30:23'),
(206, '=== Cron Job Started at 2025-12-11 23:40:44 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-11-27 05:30:23\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder emails sent: 2, Failed: 0\nPayment reminder SMS sent: 2, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-12-11 23:40:49 ===\n', '2025-12-11 23:40:49'),
(207, '=== Cron Job Started at 2025-12-31 21:39:39 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-12-11 23:40:49\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2025-12-31 21:39:41 ===\n', '2025-12-31 21:39:41'),
(208, '=== Cron Job Started at 2026-01-08 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2025-12-31 21:39:41\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-08 05:30:06 ===\n', '2026-01-08 05:30:06'),
(209, '=== Cron Job Started at 2026-01-09 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-08 05:30:06\nNext reminder due: 2026-01-11 05:30:06\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-09 05:30:02 ===\n', '2026-01-09 05:30:02'),
(210, '=== Cron Job Started at 2026-01-10 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-08 05:30:06\nNext reminder due: 2026-01-11 05:30:06\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-10 05:30:03 ===\n', '2026-01-10 05:30:03'),
(211, '=== Cron Job Started at 2026-01-11 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-08 05:30:06\nNext reminder due: 2026-01-11 05:30:06\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-11 05:30:02 ===\n', '2026-01-11 05:30:02'),
(212, '=== Cron Job Started at 2026-01-12 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-01-08 05:30:06\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-12 05:30:04 ===\n', '2026-01-12 05:30:04'),
(213, '=== Cron Job Started at 2026-01-13 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-12 05:30:04\nNext reminder due: 2026-01-15 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-13 05:30:02 ===\n', '2026-01-13 05:30:02'),
(214, '=== Cron Job Started at 2026-01-14 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-12 05:30:04\nNext reminder due: 2026-01-15 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-14 05:30:02 ===\n', '2026-01-14 05:30:02'),
(215, '=== Cron Job Started at 2026-01-15 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-12 05:30:04\nNext reminder due: 2026-01-15 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-15 05:30:02 ===\n', '2026-01-15 05:30:02'),
(216, '=== Cron Job Started at 2026-01-16 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-01-12 05:30:04\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-16 05:30:05 ===\n', '2026-01-16 05:30:05'),
(217, '=== Cron Job Started at 2026-01-17 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-16 05:30:05\nNext reminder due: 2026-01-19 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-17 05:30:02 ===\n', '2026-01-17 05:30:02'),
(218, '=== Cron Job Started at 2026-01-18 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-16 05:30:05\nNext reminder due: 2026-01-19 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-18 05:30:03 ===\n', '2026-01-18 05:30:03'),
(219, '=== Cron Job Started at 2026-01-19 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-16 05:30:05\nNext reminder due: 2026-01-19 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-19 05:30:02 ===\n', '2026-01-19 05:30:02'),
(220, '=== Cron Job Started at 2026-01-20 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-01-16 05:30:05\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-20 05:30:05 ===\n', '2026-01-20 05:30:05'),
(221, '=== Cron Job Started at 2026-01-21 05:30:02 ===\n\nRunning birthday wishes job...\nBirthday emails sent: 1, Failed: 0\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-20 05:30:05\nNext reminder due: 2026-01-23 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-21 05:30:04 ===\n', '2026-01-21 05:30:04'),
(222, '=== Cron Job Started at 2026-01-22 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-20 05:30:05\nNext reminder due: 2026-01-23 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-22 05:30:01 ===\n', '2026-01-22 05:30:01'),
(223, '=== Cron Job Started at 2026-01-23 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-20 05:30:05\nNext reminder due: 2026-01-23 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-23 05:30:03 ===\n', '2026-01-23 05:30:03'),
(224, '=== Cron Job Started at 2026-01-24 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-01-20 05:30:05\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-24 05:30:05 ===\n', '2026-01-24 05:30:05'),
(225, '=== Cron Job Started at 2026-01-25 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-24 05:30:05\nNext reminder due: 2026-01-27 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-25 05:30:02 ===\n', '2026-01-25 05:30:02'),
(226, '=== Cron Job Started at 2026-01-26 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-24 05:30:05\nNext reminder due: 2026-01-27 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-26 05:30:03 ===\n', '2026-01-26 05:30:03'),
(227, '=== Cron Job Started at 2026-01-27 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-24 05:30:05\nNext reminder due: 2026-01-27 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-27 05:30:01 ===\n', '2026-01-27 05:30:01'),
(228, '=== Cron Job Started at 2026-01-28 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-01-24 05:30:05\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-28 05:30:04 ===\n', '2026-01-28 05:30:04'),
(229, '=== Cron Job Started at 2026-01-29 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-28 05:30:04\nNext reminder due: 2026-01-31 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-29 05:30:01 ===\n', '2026-01-29 05:30:01'),
(230, '=== Cron Job Started at 2026-01-30 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-28 05:30:04\nNext reminder due: 2026-01-31 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-30 05:30:02 ===\n', '2026-01-30 05:30:02'),
(231, '=== Cron Job Started at 2026-01-31 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-01-28 05:30:04\nNext reminder due: 2026-01-31 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-01-31 05:30:02 ===\n', '2026-01-31 05:30:02'),
(232, '=== Cron Job Started at 2026-02-01 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-01-28 05:30:04\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-01 05:30:05 ===\n', '2026-02-01 05:30:05'),
(233, '=== Cron Job Started at 2026-02-02 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-01 05:30:05\nNext reminder due: 2026-02-04 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-02 05:30:02 ===\n', '2026-02-02 05:30:02'),
(234, '=== Cron Job Started at 2026-02-03 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-01 05:30:05\nNext reminder due: 2026-02-04 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-03 05:30:03 ===\n', '2026-02-03 05:30:03'),
(235, '=== Cron Job Started at 2026-02-04 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-01 05:30:05\nNext reminder due: 2026-02-04 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-04 05:30:02 ===\n', '2026-02-04 05:30:02'),
(236, '=== Cron Job Started at 2026-02-05 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-01 05:30:05\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-05 05:30:05 ===\n', '2026-02-05 05:30:05'),
(237, '=== Cron Job Started at 2026-02-06 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-05 05:30:05\nNext reminder due: 2026-02-08 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-06 05:30:02 ===\n', '2026-02-06 05:30:02'),
(238, '=== Cron Job Started at 2026-02-07 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-05 05:30:05\nNext reminder due: 2026-02-08 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-07 05:30:01 ===\n', '2026-02-07 05:30:01'),
(239, '=== Cron Job Started at 2026-02-08 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-05 05:30:05\nNext reminder due: 2026-02-08 05:30:05\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-08 05:30:02 ===\n', '2026-02-08 05:30:02'),
(240, '=== Cron Job Started at 2026-02-09 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-05 05:30:05\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-09 05:30:04 ===\n', '2026-02-09 05:30:04'),
(241, '=== Cron Job Started at 2026-02-10 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-09 05:30:04\nNext reminder due: 2026-02-12 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-10 05:30:02 ===\n', '2026-02-10 05:30:02'),
(242, '=== Cron Job Started at 2026-02-11 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-09 05:30:04\nNext reminder due: 2026-02-12 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-11 05:30:02 ===\n', '2026-02-11 05:30:02'),
(243, '=== Cron Job Started at 2026-02-12 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-09 05:30:04\nNext reminder due: 2026-02-12 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-12 05:30:02 ===\n', '2026-02-12 05:30:02'),
(244, '=== Cron Job Started at 2026-02-13 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-09 05:30:04\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder emails sent: 1, Failed: 0\nPayment reminder SMS sent: 1, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-13 05:30:04 ===\n', '2026-02-13 05:30:04'),
(245, '=== Cron Job Started at 2026-02-14 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-13 05:30:04\nNext reminder due: 2026-02-16 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-14 05:30:03 ===\n', '2026-02-14 05:30:03'),
(246, '=== Cron Job Started at 2026-02-15 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-13 05:30:04\nNext reminder due: 2026-02-16 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-15 05:30:03 ===\n', '2026-02-15 05:30:03'),
(247, '=== Cron Job Started at 2026-02-16 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-13 05:30:04\nNext reminder due: 2026-02-16 05:30:04\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-16 05:30:02 ===\n', '2026-02-16 05:30:02'),
(248, '=== Cron Job Started at 2026-02-17 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-13 05:30:04\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-17 05:30:09 ===\n', '2026-02-17 05:30:09'),
(249, '=== Cron Job Started at 2026-02-18 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-17 05:30:09\nNext reminder due: 2026-02-20 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-18 05:30:01 ===\n', '2026-02-18 05:30:01');
INSERT INTO `cron_logs` (`id`, `log_content`, `created_at`) VALUES
(250, '=== Cron Job Started at 2026-02-19 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-17 05:30:09\nNext reminder due: 2026-02-20 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-19 05:30:03 ===\n', '2026-02-19 05:30:03'),
(251, '=== Cron Job Started at 2026-02-20 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-17 05:30:09\nNext reminder due: 2026-02-20 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-20 05:30:03 ===\n', '2026-02-20 05:30:03'),
(252, '=== Cron Job Started at 2026-02-21 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-17 05:30:09\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-21 05:30:10 ===\n', '2026-02-21 05:30:10'),
(253, '=== Cron Job Started at 2026-02-22 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-21 05:30:10\nNext reminder due: 2026-02-24 05:30:10\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-22 05:30:02 ===\n', '2026-02-22 05:30:02'),
(254, '=== Cron Job Started at 2026-02-23 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-21 05:30:10\nNext reminder due: 2026-02-24 05:30:10\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-23 05:30:03 ===\n', '2026-02-23 05:30:03'),
(255, '=== Cron Job Started at 2026-02-24 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-21 05:30:10\nNext reminder due: 2026-02-24 05:30:10\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-24 05:30:02 ===\n', '2026-02-24 05:30:02'),
(256, '=== Cron Job Started at 2026-02-25 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-21 05:30:10\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-25 05:30:09 ===\n', '2026-02-25 05:30:09'),
(257, '=== Cron Job Started at 2026-02-26 05:30:01 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-25 05:30:09\nNext reminder due: 2026-02-28 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-26 05:30:01 ===\n', '2026-02-26 05:30:01'),
(258, '=== Cron Job Started at 2026-02-27 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-25 05:30:09\nNext reminder due: 2026-02-28 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-27 05:30:02 ===\n', '2026-02-27 05:30:02'),
(259, '=== Cron Job Started at 2026-02-28 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-02-25 05:30:09\nNext reminder due: 2026-02-28 05:30:09\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-02-28 05:30:04 ===\n', '2026-02-28 05:30:04'),
(260, '=== Cron Job Started at 2026-03-01 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-02-25 05:30:09\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 4, Failed: 0\nPayment reminder SMS sent: 4, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-01 05:30:19 ===\n', '2026-03-01 05:30:19'),
(261, '=== Cron Job Started at 2026-03-02 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-01 05:30:19\nNext reminder due: 2026-03-04 05:30:19\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-02 05:30:03 ===\n', '2026-03-02 05:30:03'),
(262, '=== Cron Job Started at 2026-03-03 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-01 05:30:19\nNext reminder due: 2026-03-04 05:30:19\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-03 05:30:03 ===\n', '2026-03-03 05:30:03'),
(263, '=== Cron Job Started at 2026-03-04 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-01 05:30:19\nNext reminder due: 2026-03-04 05:30:19\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-04 05:30:03 ===\n', '2026-03-04 05:30:03'),
(264, '=== Cron Job Started at 2026-03-05 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-01 05:30:19\nPayment reminder email sent to agtscoreplus@gmail.com\nPayment reminder SMS sent to 8787340650\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 4, Failed: 0\nPayment reminder SMS sent: 4, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-05 05:30:12 ===\n', '2026-03-05 05:30:12'),
(265, '=== Cron Job Started at 2026-03-06 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-05 05:30:12\nNext reminder due: 2026-03-08 05:30:12\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-06 05:30:03 ===\n', '2026-03-06 05:30:03'),
(266, '=== Cron Job Started at 2026-03-07 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-05 05:30:12\nNext reminder due: 2026-03-08 05:30:12\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-07 05:30:02 ===\n', '2026-03-07 05:30:02'),
(267, '=== Cron Job Started at 2026-03-08 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-05 05:30:12\nNext reminder due: 2026-03-08 05:30:12\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-08 05:30:04 ===\n', '2026-03-08 05:30:04'),
(268, '=== Cron Job Started at 2026-03-09 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-05 05:30:12\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-09 05:30:08 ===\n', '2026-03-09 05:30:08'),
(269, '=== Cron Job Started at 2026-03-10 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-09 05:30:08\nNext reminder due: 2026-03-12 05:30:08\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-10 05:30:03 ===\n', '2026-03-10 05:30:03'),
(270, '=== Cron Job Started at 2026-03-11 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-09 05:30:08\nNext reminder due: 2026-03-12 05:30:08\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-11 05:30:03 ===\n', '2026-03-11 05:30:03'),
(271, '=== Cron Job Started at 2026-03-12 05:30:02 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-09 05:30:08\nNext reminder due: 2026-03-12 05:30:08\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-12 05:30:02 ===\n', '2026-03-12 05:30:02'),
(272, '=== Cron Job Started at 2026-03-13 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-09 05:30:08\n\n<div style=\"border:1px solid #990000;padding-left:20px;margin:0 0 10px 0;\">\n\n<h4>A PHP Error was encountered</h4>\n\n<p>Severity: Warning</p>\n<p>Message:  fsockopen(): SSL operation failed with code 1. OpenSSL Error messages:\nerror:1408F10B:SSL routines:ssl3_get_record:wrong version number</p>\n<p>Filename: libraries/Email.php</p>\n<p>Line Number: 2066</p>\n\n\n	<p>Backtrace:</p>\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 158<br />\n			Function: send			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 260<br />\n			Function: send_mail			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 367<br />\n			Function: send_template_mail			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/controllers/Cron.php<br />\n			Line: 127<br />\n			Function: send_template_mail_with_user_feedback			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/controllers/Cron.php<br />\n			Line: 235<br />\n			Function: send_payment_reminders			</p>\n\n		\n	\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/index.php<br />\n			Line: 355<br />\n			Function: require_once			</p>\n\n		\n	\n\n</div>\n<div style=\"border:1px solid #990000;padding-left:20px;margin:0 0 10px 0;\">\n\n<h4>A PHP Error was encountered</h4>\n\n<p>Severity: Warning</p>\n<p>Message:  fsockopen(): Failed to enable crypto</p>\n<p>Filename: libraries/Email.php</p>\n<p>Line Number: 2066</p>\n\n\n	<p>Backtrace:</p>\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 158<br />\n			Function: send			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 260<br />\n			Function: send_mail			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 367<br />\n			Function: send_template_mail			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/controllers/Cron.php<br />\n			Line: 127<br />\n			Function: send_template_mail_with_user_feedback			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/controllers/Cron.php<br />\n			Line: 235<br />\n			Function: send_payment_reminders			</p>\n\n		\n	\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/index.php<br />\n			Line: 355<br />\n			Function: require_once			</p>\n\n		\n	\n\n</div>\n<div style=\"border:1px solid #990000;padding-left:20px;margin:0 0 10px 0;\">\n\n<h4>A PHP Error was encountered</h4>\n\n<p>Severity: Warning</p>\n<p>Message:  fsockopen(): Unable to connect to ssl://smtp.hostinger.com:465 (Unknown error)</p>\n<p>Filename: libraries/Email.php</p>\n<p>Line Number: 2066</p>\n\n\n	<p>Backtrace:</p>\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 158<br />\n			Function: send			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 260<br />\n			Function: send_mail			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/helpers/mail_helper.php<br />\n			Line: 367<br />\n			Function: send_template_mail			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/controllers/Cron.php<br />\n			Line: 127<br />\n			Function: send_template_mail_with_user_feedback			</p>\n\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/application/controllers/Cron.php<br />\n			Line: 235<br />\n			Function: send_payment_reminders			</p>\n\n		\n	\n		\n	\n		\n			<p style=\"margin-left:10px\">\n			File: /home/u180592607/domains/arknox.in/public_html/index.php<br />\n			Line: 355<br />\n			Function: require_once			</p>\n\n		\n	\n\n</div>Payment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-13 05:30:28 ===\n', '2026-03-13 05:30:28'),
(273, '=== Cron Job Started at 2026-03-14 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-13 05:30:27\nNext reminder due: 2026-03-16 05:30:27\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-14 05:30:03 ===\n', '2026-03-14 05:30:03'),
(274, '=== Cron Job Started at 2026-03-15 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-13 05:30:27\nNext reminder due: 2026-03-16 05:30:27\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-15 05:30:03 ===\n', '2026-03-15 05:30:03'),
(275, '=== Cron Job Started at 2026-03-19 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-13 05:30:27\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-19 05:30:34 ===\n', '2026-03-19 05:30:34'),
(276, '=== Cron Job Started at 2026-03-20 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-19 05:30:34\nNext reminder due: 2026-03-22 05:30:34\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-20 05:30:04 ===\n', '2026-03-20 05:30:04'),
(277, '=== Cron Job Started at 2026-03-21 05:30:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-19 05:30:34\nNext reminder due: 2026-03-22 05:30:34\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-21 05:30:05 ===\n', '2026-03-21 05:30:05'),
(278, '=== Cron Job Started at 2026-03-22 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-19 05:30:34\nNext reminder due: 2026-03-22 05:30:34\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-22 05:30:04 ===\n', '2026-03-22 05:30:04'),
(279, '=== Cron Job Started at 2026-03-23 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-19 05:30:34\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-23 05:30:10 ===\n', '2026-03-23 05:30:10'),
(280, '=== Cron Job Started at 2026-03-24 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-23 05:30:10\nNext reminder due: 2026-03-26 05:30:10\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-24 05:30:03 ===\n', '2026-03-24 05:30:03'),
(281, '=== Cron Job Started at 2026-03-25 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-23 05:30:10\nNext reminder due: 2026-03-26 05:30:10\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-25 05:30:04 ===\n', '2026-03-25 05:30:04'),
(282, '=== Cron Job Started at 2026-03-26 05:30:03 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-23 05:30:10\nNext reminder due: 2026-03-26 05:30:10\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-26 05:30:03 ===\n', '2026-03-26 05:30:03'),
(283, '=== Cron Job Started at 2026-03-27 05:30:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-23 05:30:10\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-27 05:30:13 ===\n', '2026-03-27 05:30:13'),
(284, '=== Cron Job Started at 2026-03-28 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-27 05:30:13\nNext reminder due: 2026-03-30 05:30:13\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-28 05:30:04 ===\n', '2026-03-28 05:30:04'),
(285, '=== Cron Job Started at 2026-03-29 05:30:04 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-27 05:30:13\nNext reminder due: 2026-03-30 05:30:13\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-29 05:30:04 ===\n', '2026-03-29 05:30:04'),
(286, '=== Cron Job Started at 2026-03-30 05:30:05 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nSkipping payment reminders job.\nFrequency: 3 days\nLast sent: 2026-03-27 05:30:13\nNext reminder due: 2026-03-30 05:30:13\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-30 05:30:05 ===\n', '2026-03-30 05:30:05'),
(287, '=== Cron Job Started at 2026-03-31 05:30:08 ===\n\nRunning birthday wishes job...\nNo birthdays today.\nBirthday wishes job completed.\n\nRunning payment reminders job...\nReminder frequency: 3 days\nLast reminder sent: 2026-03-27 05:30:13\nPayment reminder email sent to apareshde09@gmail.com\nPayment reminder SMS sent to 9402305207\nPayment reminder email sent to tannnifar@gmail.com\nPayment reminder SMS sent to 8294426794\nPayment reminder email sent to adityadigital200@gmail.com\nPayment reminder SMS sent to 7085276770\nPayment reminder emails sent: 3, Failed: 0\nPayment reminder SMS sent: 3, Failed: 0\nPayment reminders job completed.\n\nRunning remember token cleanup job...\nRemember token cleanup job completed.\n\n=== Cron Job Completed at 2026-03-31 05:30:15 ===\n', '2026-03-31 05:30:15');

-- --------------------------------------------------------

--
-- Table structure for table `email_otp_verification`
--

CREATE TABLE `email_otp_verification` (
  `id` int(10) UNSIGNED NOT NULL,
  `email` varchar(100) NOT NULL,
  `otp` varchar(10) NOT NULL,
  `created_at` datetime NOT NULL,
  `expires_at` datetime NOT NULL,
  `is_verified` tinyint(1) NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `email_otp_verification`
--

INSERT INTO `email_otp_verification` (`id`, `email`, `otp`, `created_at`, `expires_at`, `is_verified`) VALUES
(5, 'hanumana.ram@tharpay.com', '756740', '2025-08-10 05:16:09', '2025-08-10 05:31:09', 0);

-- --------------------------------------------------------

--
-- Table structure for table `employees`
--

CREATE TABLE `employees` (
  `id` int(11) NOT NULL,
  `email` varchar(255) NOT NULL,
  `name` varchar(255) NOT NULL,
  `phone` varchar(15) NOT NULL,
  `emp_number` varchar(50) DEFAULT NULL,
  `position` varchar(255) NOT NULL,
  `salary` decimal(10,2) NOT NULL,
  `blood_group` varchar(10) NOT NULL,
  `religion` varchar(50) NOT NULL,
  `gender` varchar(10) NOT NULL,
  `age` int(11) NOT NULL,
  `date_of_birth` date NOT NULL,
  `address` text NOT NULL,
  `starting_date` date NOT NULL,
  `ending_date` date NOT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  `status` enum('Active','Inactive') DEFAULT 'Active'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

--
-- Dumping data for table `employees`
--

INSERT INTO `employees` (`id`, `email`, `name`, `phone`, `emp_number`, `position`, `salary`, `blood_group`, `religion`, `gender`, `age`, `date_of_birth`, `address`, `starting_date`, `ending_date`, `created_at`, `updated_at`, `status`) VALUES
(1, 'admin@gmail.com', 'Rahul Baisnab', '123456789', 'EMP12025DEV12', 'Developer', 122.00, '', '', '', 0, '2025-01-12', 'rahul baisnab, 37 Uttar Para Tepania Udaipur Gomati Tripura pin:- 799114 phone-96122 05239', '2025-01-12', '2025-01-31', '2025-01-12 10:29:34', '2025-01-12 10:29:34', 'Active'),
(3, 'hossainakash22958@gmail.com', 'Akash hossain', '9366662076', 'EMP22025DEV01', 'Developer', 15000.00, 'AB+', 'Muslim', 'Male', 23, '2001-04-21', 'Akash hossain, 37 Uttar Para Tepania Udaipur Gomati Tripura pin:- 799114', '2024-07-01', '2027-12-31', '2025-01-12 10:38:41', '2025-01-12 10:38:41', 'Active'),
(4, 'gourabchoudhury36@gamil.com', 'Gourab Choudhury', '6033239556', 'EMP42025ADV01', 'Advocate', 10000.00, 'O+', 'Muslim', 'Male', 22, '2002-12-31', 'A..K Road, near western club, south ramnagar ', '2024-07-01', '2027-12-31', '2025-01-12 14:44:29', '2025-01-12 14:44:29', 'Active');

-- --------------------------------------------------------

--
-- Table structure for table `faqs`
--

CREATE TABLE `faqs` (
  `id` int(11) NOT NULL,
  `question` varchar(255) NOT NULL,
  `answer` text NOT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `faqs`
--

INSERT INTO `faqs` (`id`, `question`, `answer`, `created_at`) VALUES
(1, 'How can I pay?', 'You can pay using credit/debit cards, PayPal, or bank transfers. We also support various payment gateways for your convenience.', '2024-10-14 17:32:55'),
(2, 'How do I set up my account?', 'To set up an account, click on the \"Sign Up\" button, fill in the necessary details, and verify your email.', '2024-10-14 17:32:55'),
(3, 'What is the process to get a refund?', 'Refunds can be requested through our support team within 30 days of purchase. The refund will be processed within 7 business days.', '2024-10-14 17:32:55'),
(4, 'Is there customer support available?', 'Yes, our customer support is available 24/7 via email, phone, and live chat.', '2024-10-14 17:32:55'),
(5, 'Can I change my subscription plan?', 'Yes, you can change your subscription plan from your account settings or by contacting our support team.', '2024-10-14 17:32:55'),
(6, 'Do you offer any discounts?', 'We regularly offer discounts during special promotions. Keep an eye on our website or subscribe to our newsletter for updates.', '2024-10-14 17:32:55');

-- --------------------------------------------------------

--
-- Table structure for table `images`
--

CREATE TABLE `images` (
  `id` int(11) NOT NULL,
  `image_name` varchar(255) NOT NULL,
  `image_url` varchar(255) DEFAULT NULL,
  `upload_date` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `images`
--

INSERT INTO `images` (`id`, `image_name`, `image_url`, `upload_date`) VALUES
(36, '68388dc308cb2_slider.jpeg', NULL, '2025-05-29 18:39:31'),
(37, '6838af2025456_slider2.jpeg', NULL, '2025-05-29 21:01:52');

-- --------------------------------------------------------

--
-- Table structure for table `messages`
--

CREATE TABLE `messages` (
  `id` int(11) NOT NULL,
  `username` varchar(50) NOT NULL,
  `email` varchar(100) NOT NULL,
  `name` varchar(100) NOT NULL,
  `message` text NOT NULL,
  `category` enum('support','project','update','status','payment','others') NOT NULL,
  `otherText` varchar(255) DEFAULT NULL,
  `status` enum('unread','read') DEFAULT 'unread',
  `created_at` timestamp NOT NULL DEFAULT current_timestamp(),
  `reply` text DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

-- --------------------------------------------------------

--
-- Table structure for table `migrations`
--

CREATE TABLE `migrations` (
  `version` bigint(20) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `migrations`
--

INSERT INTO `migrations` (`version`) VALUES
(10);

-- --------------------------------------------------------

--
-- Table structure for table `offline_payments`
--

CREATE TABLE `offline_payments` (
  `id` int(11) NOT NULL,
  `payment_id` int(11) NOT NULL,
  `user_id` int(11) NOT NULL,
  `name` varchar(255) NOT NULL,
  `uft_number` varchar(100) NOT NULL,
  `amount` decimal(10,2) NOT NULL,
  `screenshot` varchar(255) NOT NULL,
  `created_at` datetime NOT NULL,
  `status` enum('pending','success','rejected') DEFAULT 'pending'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `offline_payments`
--

INSERT INTO `offline_payments` (`id`, `payment_id`, `user_id`, `name`, `uft_number`, `amount`, `screenshot`, `created_at`, `status`) VALUES
(6, 176, 58, 'Aparesh De', '519024693798', 2500.00, 'screenshot_1752057982_58.jpeg', '2025-07-09 12:46:22', 'success'),
(7, 177, 58, 'Aparesh De', '519561051895', 2500.00, 'screenshot_1752486744_58.jpeg', '2025-07-14 11:52:24', 'success'),
(8, 179, 51, 'Rahul Baisnab', 'T2502191541473559431011', 4375.00, 'screenshot_1753014103_51.jpeg', '2025-07-20 14:21:43', 'success'),
(9, 180, 51, 'Rahul Baisnab', 'T2501101438453009718278', 4375.00, 'screenshot_1753014150_51.jpeg', '2025-07-20 14:22:30', 'success'),
(10, 216, 54, 'Akash Hossain', 'rtytrytrytryrty', 5.00, 'screenshot_1759046270_54.png', '2025-09-28 09:57:50', 'success'),
(11, 169, 53, 'Hacker 2.0', 'T2510021754584021554830', 1300.00, 'screenshot_1760331783_53.jpg', '2025-10-13 05:03:03', 'success'),
(12, 170, 53, 'Hacker 2.0', 'T2510151726124622512168', 1300.00, 'screenshot_1760529783_53.jpeg', '2025-10-15 12:03:03', 'success'),
(13, 171, 53, 'Hacker 2.0', 'T2510151726433087269106', 1300.00, 'screenshot_1760529864_53.jpeg', '2025-10-15 12:04:24', 'success'),
(14, 318, 61, 'Mehadi Hassan', '11202951743', 4000.00, 'screenshot_1760545693_61.jpg', '2025-10-15 16:28:13', 'success'),
(15, 319, 61, 'Mehadi Hassan', '112029826138', 4000.00, 'screenshot_1760545720_61.jpg', '2025-10-15 16:28:40', 'success'),
(16, 172, 53, 'Hacker 2.0', 'T2511062049262064997674', 1300.00, 'screenshot_1762442574_53.jpg', '2025-11-06 20:52:54', 'success');

-- --------------------------------------------------------

--
-- Table structure for table `offline_payment_settings`
--

CREATE TABLE `offline_payment_settings` (
  `id` int(11) NOT NULL,
  `instructions` text NOT NULL,
  `is_active` tinyint(1) NOT NULL DEFAULT 1,
  `updated_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `offline_payment_settings`
--

INSERT INTO `offline_payment_settings` (`id`, `instructions`, `is_active`, `updated_at`) VALUES
(1, '<p>NAME : ARKNOX</p><p>A/C : 924020029764814</p><p>IFSC : UTIB0001598</p><p>AXIS BANK UDAIPUR BRANCH</p><p><br></p><p>( <font style=\"\" color=\"#000000\"><span style=\"\" times=\"\" new=\"\" roman\";\"=\"\"><span style=\"background-color: rgb(255, 255, 255);\">Please note this process may take some time to review usually </span><span style=\"background-color: rgb(255, 255, 0);\">24 Hours to 48 hours</span><span style=\"background-color: rgb(255, 255, 255);\"> and after the review it will automatically do the changes respected to your account</span></span></font><span style=\"background-color: rgb(255, 255, 255);\"><font style=\"\" color=\"#ffff00\">&nbsp;</font><font style=\"\" color=\"#000000\">)</font></span><span style=\"font-family: \" times=\"\" new=\"\" roman\";\"=\"\">﻿</span></p>', 1, '2025-07-09 12:37:19');

-- --------------------------------------------------------

--
-- Table structure for table `online_payments`
--

CREATE TABLE `online_payments` (
  `id` int(11) NOT NULL,
  `payment_id` int(11) NOT NULL,
  `transaction_id` varchar(255) NOT NULL,
  `order_id` varchar(255) NOT NULL,
  `status` enum('completed','failed','refunded') NOT NULL,
  `payment_method` varchar(50) NOT NULL,
  `payment_details` text DEFAULT NULL,
  `created_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `online_payments`
--

INSERT INTO `online_payments` (`id`, `payment_id`, `transaction_id`, `order_id`, `status`, `payment_method`, `payment_details`, `created_at`) VALUES
(11, 131, 'pay_QdT6rl1BThDzmV', 'order_QdT6bioQkOYV0a', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QdT6rl1BThDzmV\",\"razorpay_order_id\":\"order_QdT6bioQkOYV0a\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FkVDZiaW9Ra09ZVjBhIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RZFQ2cmwxQlRoRHptViIsIm5vbmNlIjoiMmY1NmNmODA2MmUwOTUzM2VkZWE5YjNkNmExMzgxYTciLCJ0aW1lc3RhbXAiOjE3NDkxMTY0NTAsImV4cCI6MTc0OTEyMDA1MCwiaWF0IjoxNzQ5MTE2NDUwfQ.q-nOh6oWATDLqC5JczgIDJrCJZ8XygFH-HcP7GXCN7g\",\"response_hmac\":\"b897b7c413d21bfd143896ff35596d28b1376c9e8265a9331cd6eccca7efbb3b\"}', '2025-06-05 09:40:50'),
(12, 21, 'pay_QdftFNsv2mZ21I', 'order_QdfsxFKRcDwuTD', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QdftFNsv2mZ21I\",\"razorpay_order_id\":\"order_QdfsxFKRcDwuTD\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FkZnN4RktSY0R3dVREIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RZGZ0Rk5zdjJtWjIxSSIsIm5vbmNlIjoiZDMwN2E5ZjZjM2U0Mjk2MjE1MDExN2RmNGYwMmM3YjgiLCJ0aW1lc3RhbXAiOjE3NDkxNjE0NTUsImV4cCI6MTc0OTE2NTA1NSwiaWF0IjoxNzQ5MTYxNDU1fQ.RgaO9fklzmKou2VfeKpbPyZvRy3QFwxSkFFpQbAr_uU\",\"response_hmac\":\"2bc9f4525f8b96375210eccf32a74a2748dbb46b00927f5d567c6dedabc74197\"}', '2025-06-06 00:10:55'),
(13, 163, 'pay_QjVTh9KadbBmfF', 'order_QjVSw9YYf5WHTo', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QjVTh9KadbBmfF\",\"razorpay_order_id\":\"order_QjVSw9YYf5WHTo\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FqVlN3OVlZZjVXSFRvIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RalZUaDlLYWRiQm1mRiIsIm5vbmNlIjoiODYxNjE0MDQ0MzAyZmI4MmUzZDVhNjM0YWY1MDc1ZDAiLCJ0aW1lc3RhbXAiOjE3NTA0MzQ4MjYsImV4cCI6MTc1MDQzODQyNiwiaWF0IjoxNzUwNDM0ODI2fQ.ZTtv7R3xsM6zqrWwDA5cisde5e61ef7sBa3yl9jsabQ\",\"response_hmac\":\"59890aa7a0ebb7c23dc8ec4e17c4d922fce46324458bf4cccecec1b02bb30a3b\"}', '2025-06-20 17:53:46'),
(14, 173, 'pay_QoCyo92YPbUg4M', 'order_QoCx0IPXfMxQS0', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QoCyo92YPbUg4M\",\"razorpay_order_id\":\"order_QoCx0IPXfMxQS0\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FvQ3gwSVBYZk14UVMwIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rb0N5bzkyWVBiVWc0TSIsIm5vbmNlIjoiNzk5YWRhYTc1ZjlkYzUwMDQ5YjE2ZTFmNmZlMDkyM2EiLCJ0aW1lc3RhbXAiOjE3NTE0NjEzODQsImV4cCI6MTc1MTQ2NDk4NCwiaWF0IjoxNzUxNDYxMzg0fQ.Ka2oDm7kqNYgox_KDOj0-QXJ5rr70KZMKdV27BAfRlo\",\"response_hmac\":\"c5e7fecb2f0114001a73aeecdcb9c1988ab4cbc61cbed860032a1f1bcbe1a8ee\"}', '2025-07-02 15:03:04'),
(15, 164, 'pay_QotXz8sodHk6B1', 'order_QotWX6IY1Zndna', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QotXz8sodHk6B1\",\"razorpay_order_id\":\"order_QotWX6IY1Zndna\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FvdFdYNklZMVpuZG5hIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rb3RYejhzb2RIazZCMSIsIm5vbmNlIjoiNGQ5NGI0ZjIyNDQzOTRiNWNmNmNiMjllNzJjZjYzNzIiLCJ0aW1lc3RhbXAiOjE3NTE2MTEyODgsImV4cCI6MTc1MTYxNDg4OCwiaWF0IjoxNzUxNjExMjg4fQ.IooO6Epa3bYE-cKKsrGDOjjflJdmIvYbsmALFX1ZzM4\",\"response_hmac\":\"a54bb8d7b37fd6b32d36a090ae0124fc464f805cf8d2b9090110eef258984b82\"}', '2025-07-04 08:41:28'),
(16, 174, 'pay_QpLMe2AQdqa9fZ', 'order_QpLMKGgltaitLa', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QpLMe2AQdqa9fZ\",\"razorpay_order_id\":\"order_QpLMKGgltaitLa\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FwTE1LR2dsdGFpdExhIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RcExNZTJBUWRxYTlmWiIsIm5vbmNlIjoiZGQwMTA5M2NkNDg1MjhmMDQwNmY5YjQwOWMyMTQzZDQiLCJ0aW1lc3RhbXAiOjE3NTE3MDkyNTEsImV4cCI6MTc1MTcxMjg1MSwiaWF0IjoxNzUxNzA5MjUxfQ.qMt1EG33UpBBIJIgALtkPVkTcLY5x_sSOPc7J1D9hbA\",\"response_hmac\":\"daa178291c039d347b34115e5c5f04550490ec5d9f28e916d04cc9abe87638ab\"}', '2025-07-05 11:54:11'),
(17, 175, 'pay_QqVjfDx5zKk738', 'order_QqVjHodZYpzwDM', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QqVjfDx5zKk738\",\"razorpay_order_id\":\"order_QqVjHodZYpzwDM\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FxVmpIb2RaWXB6d0RNIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RcVZqZkR4NXpLazczOCIsIm5vbmNlIjoiMDgxYzFjNTRkM2I2YjBmYTcxY2IzODY0NThjYTgxZjUiLCJ0aW1lc3RhbXAiOjE3NTE5NjQxMTQsImV4cCI6MTc1MTk2NzcxNCwiaWF0IjoxNzUxOTY0MTE0fQ.szNa5lbNoGGWcmIg8QDX-8aUTT2xLKecJw7szAJWpb4\",\"response_hmac\":\"65b6bde3a4953bb50305a7b25c77d040bf9b30ff7994f89a83e7b77b9fa87412\"}', '2025-07-08 10:41:54'),
(18, 166, 'pay_QtPlBdeY5z7j2N', 'order_QtPktJo3bybSHK', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QtPlBdeY5z7j2N\",\"razorpay_order_id\":\"order_QtPktJo3bybSHK\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F0UGt0Sm8zYnliU0hLIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RdFBsQmRlWTV6N2oyTiIsIm5vbmNlIjoiNmM5NTk3NThkZjM4MmQzMGUyNzE0YTEzNDQ5MmFhYjIiLCJ0aW1lc3RhbXAiOjE3NTI1OTgxMDcsImV4cCI6MTc1MjYwMTcwNywiaWF0IjoxNzUyNTk4MTA3fQ.wbhtTHVgNi_skF5gDad5226gumlyuf56nWeD8ZvtKOM\",\"response_hmac\":\"ebecd3af3e94b80df7218f6d801a189ec2b2729fb89c34e23731f91797f1900f\"}', '2025-07-15 18:48:27'),
(19, 183, 'pay_QvMhQK19BMlmHo', 'order_QvMgynla2EvmR4', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QvMhQK19BMlmHo\",\"razorpay_order_id\":\"order_QvMgynla2EvmR4\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F2TWd5bmxhMkV2bVI0IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rdk1oUUsxOUJNbG1IbyIsIm5vbmNlIjoiNDJhYjkwYjM0NmUxODg3ZmY3Y2M0ZTdjNzIwOTQzZjYiLCJ0aW1lc3RhbXAiOjE3NTMwMjQwMjAsImV4cCI6MTc1MzAyNzYyMCwiaWF0IjoxNzUzMDI0MDIwfQ.QQZvYtDK0Aazeno-cKt16zTQEjQn5Eu8HJGBE2uEDSo\",\"response_hmac\":\"238d61ad9d776c291dcd1e2f8c9ce6d640d88d9fbe4f0479287b777d022fef7d\"}', '2025-07-20 17:07:00'),
(20, 165, 'pay_QwDKlq3q8ReHYd', 'order_QwDKVzYMBX04RB', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QwDKlq3q8ReHYd\",\"razorpay_order_id\":\"order_QwDKVzYMBX04RB\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F3REtWellNQlgwNFJCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rd0RLbHEzcThSZUhZZCIsIm5vbmNlIjoiNDU0Y2RiODcwNWU0NTAzYWM1MGZlZjRhOGZiODA3NDQiLCJ0aW1lc3RhbXAiOjE3NTMyMDkzNTMsImV4cCI6MTc1MzIxMjk1MywiaWF0IjoxNzUzMjA5MzUzfQ.5iD-3tAsNMEzZ11wcClj5B1Jt-LOSEAcdeGf2IvwbFk\",\"response_hmac\":\"3abd99391c237ff54f1166a6491893feff103b72a0e25e74c5f9cd2e2c83988f\"}', '2025-07-22 20:35:53'),
(21, 195, 'pay_QwzF3MvyOYZF1E', 'order_QwzEdmX5iwSWmT', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QwzF3MvyOYZF1E\",\"razorpay_order_id\":\"order_QwzEdmX5iwSWmT\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F3ekVkbVg1aXdTV21UIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rd3pGM012eU9ZWkYxRSIsIm5vbmNlIjoiMDAwMjA1MzFlODlkNTBjMzcwOGY4NmJmYjE0YzljZTkiLCJ0aW1lc3RhbXAiOjE3NTMzNzgwNjcsImV4cCI6MTc1MzM4MTY2NywiaWF0IjoxNzUzMzc4MDY3fQ.E5yGm_8JzKvsnN_Dunx5vYYUWAvPzuZ67IcbYCplC34\",\"response_hmac\":\"781608b3511287bdefcce701d8322dbf8e45ffd064e63e9ed23648ef5543d492\"}', '2025-07-24 19:27:47'),
(22, 196, 'pay_QyUiuLlmCfbFLT', 'order_QyUiKZY8VQxucb', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_QyUiuLlmCfbFLT\",\"razorpay_order_id\":\"order_QyUiKZY8VQxucb\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F5VWlLWlk4VlF4dWNiIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9ReVVpdUxsbUNmYkZMVCIsIm5vbmNlIjoiYzVjYTcwMDViYzNkZjA2YTQyZGJmMWQ2MGY3MGE4MDkiLCJ0aW1lc3RhbXAiOjE3NTM3MDcyOTEsImV4cCI6MTc1MzcxMDg5MSwiaWF0IjoxNzUzNzA3MjkxfQ.Afp95iKwLZUPbc7Kpg7EKYz_-srorZQnHD5RcIMfZMo\",\"response_hmac\":\"d1a1c225141a073366cd00eb5fa5e3cfc2fbb432560e52442053c65642f81133\"}', '2025-07-28 14:54:51'),
(23, 197, 'pay_R1caR2S8VyNHYl', 'order_R1cZnyqxlDa9QX', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_R1caR2S8VyNHYl\",\"razorpay_order_id\":\"order_R1cZnyqxlDa9QX\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1IxY1pueXF4bERhOVFYIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SMWNhUjJTOFZ5TkhZbCIsIm5vbmNlIjoiYTVjZTFhZmI4ZDI0MzhlMjgyMGE0YmRmZjIyYTgwN2MiLCJ0aW1lc3RhbXAiOjE3NTQzODk5OTAsImV4cCI6MTc1NDM5MzU5MCwiaWF0IjoxNzU0Mzg5OTkwfQ.xj60kGJsLoHmrSZItapkvDvZFCMyBy-T9HsGbBln5xw\",\"response_hmac\":\"5b6fa203024f161bf3e48eb7d6920a70e390630a6737682e5b54b7a91235ed1c\"}', '2025-08-05 12:33:10'),
(24, 167, 'pay_R3YS2rS0NoLhcN', 'order_R3YQoNtW5HM4Ff', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_R3YS2rS0NoLhcN\",\"razorpay_order_id\":\"order_R3YQoNtW5HM4Ff\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1IzWVFvTnRXNUhNNEZmIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SM1lTMnJTME5vTGhjTiIsIm5vbmNlIjoiZGMyMTVmZDllZjk2YzdiNDgyMDhiMmUwZjI0MzhkNTUiLCJ0aW1lc3RhbXAiOjE3NTQ4MTIxMDAsImV4cCI6MTc1NDgxNTcwMCwiaWF0IjoxNzU0ODEyMTAwfQ.TOvngF7JxH5eFpYjn0kPacfBpFhxjPGOIYpqTPxkNhY\",\"response_hmac\":\"5f500977dc7335ceae4a65cfd9285b0234c4452b6fa8a1f78dda7add8c2e9e62\"}', '2025-08-10 09:48:20'),
(25, 168, 'pay_RHxDuNmg2ra2SY', 'order_RHxCjrMCet0cMx', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RHxDuNmg2ra2SY\",\"razorpay_order_id\":\"order_RHxCjrMCet0cMx\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JIeENqck1DZXQwY014IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SSHhEdU5tZzJyYTJTWSIsIm5vbmNlIjoiN2I3Njg5YTE2NzhkOGM1ZjZmZGNhYjA2Y2QxNzc3MDAiLCJ0aW1lc3RhbXAiOjE3NTc5NTYwOTcsImV4cCI6MTc1Nzk1OTY5NywiaWF0IjoxNzU3OTU2MDk3fQ.jtI76tlmN_ZV5ZytB_z_wiWfvzEkKaZgTTLG7n1yyXM\",\"response_hmac\":\"16e3374e8ed4de1d3cb3ecd26eba52051ecf2177a9e53400c62f65ec92f0871d\"}', '2025-09-15 19:08:17'),
(26, 202, 'pay_RMkaaGnPsGYRcB', 'order_RMkZnj50jF6Roi', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RMkaaGnPsGYRcB\",\"razorpay_order_id\":\"order_RMkZnj50jF6Roi\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNa1puajUwakY2Um9pIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STWthYUduUHNHWVJjQiIsIm5vbmNlIjoiYzEzYTg1ZTViN2Y5ZTkwMTRmZTYzYTQ0ZmRlNmU2Y2UiLCJ0aW1lc3RhbXAiOjE3NTkwMDMzNDEsImV4cCI6MTc1OTAwNjk0MSwiaWF0IjoxNzU5MDAzMzQxfQ.mJtewU44lb72Ly0zI922AL35SBVAYlrGybGOQGBkbKc\",\"response_hmac\":\"18049941c07825c8139e4b0182e5693d271af4096a5c65da9fd275bcbd0b6535\"}', '2025-09-27 22:02:22'),
(27, 215, 'pay_RMmNslEuGEHcZG', 'order_RMmNdMnx6F2EpN', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RMmNslEuGEHcZG\",\"razorpay_order_id\":\"order_RMmNdMnx6F2EpN\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNbU5kTW54NkYyRXBOIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STW1Oc2xFdUdFSGNaRyIsIm5vbmNlIjoiZjY5MDVmYjVjYzk3YjRkZTc3MjFhZTZkYmNhZWJjOTEiLCJ0aW1lc3RhbXAiOjE3NTkwMDk2NjIsImV4cCI6MTc1OTAxMzI2MiwiaWF0IjoxNzU5MDA5NjYyfQ.g8x4gu-A8yUxq8oV-twrp1stUHfcmhsnKUdeFFXxGn4\",\"response_hmac\":\"031554e668f44bdc975573dd78fc140763c8d28dd52efe0c52bb74ccfa210f59\"}', '2025-09-27 23:47:42'),
(28, 212, 'pay_RMw35Vj9zyzgMz', 'order_RMw2oCJ1TjeAZQ', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RMw35Vj9zyzgMz\",\"razorpay_order_id\":\"order_RMw2oCJ1TjeAZQ\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNdzJvQ0oxVGplQVpRIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STXczNVZqOXp5emdNeiIsIm5vbmNlIjoiYWRmZjAxNWI5NDhlMmNlNWU3ZTYzMjExY2Y1MjFkN2IiLCJ0aW1lc3RhbXAiOjE3NTkwNDM2OTksImV4cCI6MTc1OTA0NzI5OSwiaWF0IjoxNzU5MDQzNjk5fQ.JiM_g70mlOte9xfaobudhexK561pddXOzmpnRhco_6M\",\"response_hmac\":\"227bfe70eefcca26106fe2bd21793cb1004ad7c9293e2a572aa4eab4600a1dbf\"}', '2025-09-28 09:14:59'),
(29, 213, 'pay_RMwEoaFWfLPcHQ', 'order_RMwEVXcdAkGJkd', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RMwEoaFWfLPcHQ\",\"razorpay_order_id\":\"order_RMwEVXcdAkGJkd\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNd0VWWGNkQWtHSmtkIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STXdFb2FGV2ZMUGNIUSIsIm5vbmNlIjoiNDgxN2E5ZTUxMWMyYjhjNTg5NzIzOThmMjE3NjljZWQiLCJ0aW1lc3RhbXAiOjE3NTkwNDQzNjUsImV4cCI6MTc1OTA0Nzk2NSwiaWF0IjoxNzU5MDQ0MzY1fQ.sdDOQSa96SSpX1ad0jnk9lEmohdJ4lIJqpOUFywHALM\",\"response_hmac\":\"baaad745468fb61f6ed8c9c51f9a20b77e387a3f8e045bc948aed266fb245842\"}', '2025-09-28 09:26:05'),
(30, 214, 'pay_RMwjDCQjiz3PR7', 'order_RMwiw8o8kMtzPZ', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RMwjDCQjiz3PR7\",\"razorpay_order_id\":\"order_RMwiw8o8kMtzPZ\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNd2l3OG84a010elBaIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STXdqRENRaml6M1BSNyIsIm5vbmNlIjoiMWE0Yjk2OGZhMWFlMjhlZGI2ZTI3MWU3ZTM0YzhmZWIiLCJ0aW1lc3RhbXAiOjE3NTkwNDYwOTIsImV4cCI6MTc1OTA0OTY5MiwiaWF0IjoxNzU5MDQ2MDkyfQ.SYAWky-Hbtsd8JSVY5BjShvpSOqEXl3GJOGDZ0dcWNk\",\"response_hmac\":\"9ac104e6a2823ad7902619a8e65d201f4c4d3f07e292cf57b14483aaad442db2\"}', '2025-09-28 09:54:52'),
(31, 217, 'pay_RNQ1wZwExs6KVJ', 'order_RNQ1deNS5OD0of', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RNQ1wZwExs6KVJ\",\"razorpay_order_id\":\"order_RNQ1deNS5OD0of\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JOUTFkZU5TNU9EMG9mIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STlExd1p3RXhzNktWSiIsIm5vbmNlIjoiZWJiZTA4MjM4ZmVhODljNjk0OWNhOGIxZWFmODY1ODIiLCJ0aW1lc3RhbXAiOjE3NTkxNDkyODgsImV4cCI6MTc1OTE1Mjg4OCwiaWF0IjoxNzU5MTQ5Mjg4fQ.ppK51p4sLyPth6XZWB7CEEajOZHgtkC-kr0_bCoKpdk\",\"response_hmac\":\"5e42bb300e47b7568df0b3d7e81d9d50328299a12db298e01b4643402ec8643b\"}', '2025-09-29 14:34:48'),
(32, 321, '4511587444', '4511587444', '', 'Cashfree', '{\"base_amount\":\"2.00\",\"tax_amount\":\"0.36\",\"total_amount\":\"2.36\"}', '2025-10-29 11:40:42'),
(33, 321, '4840434707', '4840434707', '', 'Cashfree', '{\"base_amount\":\"2.00\",\"tax_amount\":\"0.36\",\"total_amount\":\"2.36\"}', '2025-10-29 11:40:48'),
(34, 321, 'pay_RcX4lkE9UQZKv0', 'order_RcX394Hpmc7CdP', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RcX4lkE9UQZKv0\",\"razorpay_order_id\":\"order_RcX394Hpmc7CdP\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JjWDM5NEhwbWM3Q2RQIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SY1g0bGtFOVVRWkt2MCIsIm5vbmNlIjoiMWVlYmQ1OTRiOTcwOTdkM2IxMTZkMGYzYTMzMDQ4YTQiLCJ0aW1lc3RhbXAiOjE3NjI0NDkxNjIsImV4cCI6MTc2MjQ1Mjc2MiwiaWF0IjoxNzYyNDQ5MTYyfQ.jhShpJ5zrDVf-d7Qrbf7klmQwZlxApuhhSd1lsInmac\",\"response_hmac\":\"d909a805ceff5e25dd9661161a6e4239c25c416f6f4123ebd379e4a012beebb4\",\"gst_breakdown\":{\"base_amount\":2.36,\"tax_amount\":0.42,\"tax_rate\":18,\"total_amount\":2.78}}', '2025-11-06 22:42:42'),
(35, 320, 'pay_Rdx41VYdDbZ7jm', 'order_Rdx3ooTzgFJcq5', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_Rdx41VYdDbZ7jm\",\"razorpay_order_id\":\"order_Rdx3ooTzgFJcq5\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JkeDNvb1R6Z0ZKY3E1IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZHg0MVZZZERiWjdqbSIsIm5vbmNlIjoiOTUwYmY2YjNjNWNhN2U0ZDhkYjM5ZDJjN2RhOWUyMGYiLCJ0aW1lc3RhbXAiOjE3NjI3NTkwMjEsImV4cCI6MTc2Mjc2MjYyMSwiaWF0IjoxNzYyNzU5MDIxfQ.v4fCmZmTTjPdcGWVdmQawdQwzAP2q33B0sN2JktinxM\",\"response_hmac\":\"8291cd116d5bdda4bf44a52f073988c3acdb8232fd7d02e21bc08cfc37f407ca\",\"gst_breakdown\":{\"base_amount\":2000,\"tax_amount\":360,\"tax_rate\":18,\"total_amount\":2360}}', '2025-11-10 12:47:01'),
(36, 198, 'pay_Rdx4syFlSDHay8', 'order_Rdx4geu8g9Cfqd', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_Rdx4syFlSDHay8\",\"razorpay_order_id\":\"order_Rdx4geu8g9Cfqd\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JkeDRnZXU4ZzlDZnFkIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZHg0c3lGbFNESGF5OCIsIm5vbmNlIjoiODllZDE2ZDNkYjUzMTk0ZGMxMTdiNTA4ZjIwOTNlY2UiLCJ0aW1lc3RhbXAiOjE3NjI3NTkwNjksImV4cCI6MTc2Mjc2MjY2OSwiaWF0IjoxNzYyNzU5MDY5fQ.jOxilOyUU-y_foW4SpKjfMDpeNij_pORCVzfJYZqKRo\",\"response_hmac\":\"f6d3ed4a78ae3b859af32a62a789732cf6936cab6d90c3165acae0d8b0c8f9c6\",\"gst_breakdown\":{\"base_amount\":1000,\"tax_amount\":180,\"tax_rate\":18,\"total_amount\":1180}}', '2025-11-10 12:47:49'),
(37, 181, 'pay_Rgg5WNtdc3utVT', 'order_Rgg5F7tSdGrcO7', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_Rgg5WNtdc3utVT\",\"razorpay_order_id\":\"order_Rgg5F7tSdGrcO7\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JnZzVGN3RTZEdyY083IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZ2c1V050ZGMzdXRWVCIsIm5vbmNlIjoiOGQwOWFlNjIwMmU0ZTM1ZmZlNjYxZjAwNjRlYjVhOWUiLCJ0aW1lc3RhbXAiOjE3NjMzNTQyODQsImV4cCI6MTc2MzM1Nzg4NCwiaWF0IjoxNzYzMzU0Mjg0fQ.jv46nXmEDlDtVfZ5gcZEDRrvIqhyJxLmN_bp7w9OXfM\",\"response_hmac\":\"d0c4d70855eaec1f983c82bc91eb33d5b81a35604a78562091a3442e6d377d08\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-17 10:08:04'),
(38, 184, 'pay_RggJVbqXRGOv0w', 'order_RggIl6rakqZkzA', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RggJVbqXRGOv0w\",\"razorpay_order_id\":\"order_RggIl6rakqZkzA\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JnZ0lsNnJha3Faa3pBIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZ2dKVmJxWFJHT3YwdyIsIm5vbmNlIjoiM2I5YTYwOGIwN2M5ZGQ0NDk1YWE4MDQ5ODFhY2E4YTEiLCJ0aW1lc3RhbXAiOjE3NjMzNTUwNjgsImV4cCI6MTc2MzM1ODY2OCwiaWF0IjoxNzYzMzU1MDY4fQ.b7KNETVHEcQ9Rfjbuo62-zLhrAAgdSYpdl2TBFpca9o\",\"response_hmac\":\"56274409fc82c0c448a8b770a023697cb8c76e404cd1b90e039056d0343c5790\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-17 10:21:08'),
(39, 182, 'pay_RiKLv6kCWCchIt', 'order_RiKLcRuHZm6JnA', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RiKLv6kCWCchIt\",\"razorpay_order_id\":\"order_RiKLcRuHZm6JnA\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JpS0xjUnVIWm02Sm5BIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SaUtMdjZrQ1dDY2hJdCIsIm5vbmNlIjoiZDA5NDk0ZTAwZjcwMjZiYjM5NmZmM2IyY2NlOWNkNWUiLCJ0aW1lc3RhbXAiOjE3NjM3MTQ0MTIsImV4cCI6MTc2MzcxODAxMiwiaWF0IjoxNzYzNzE0NDEyfQ.dXZFyCS5G62VzjItl9Znb2wha33uovo2Om1YZZYsaWU\",\"response_hmac\":\"0be12cd145bfb022b138bab95199208acc8e2323ae64f54b176fb044660f06a3\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-21 14:10:12'),
(40, 185, 'pay_RkKN7acaYE6l49', 'order_RkKMzY6xtOhezV', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RkKN7acaYE6l49\",\"razorpay_order_id\":\"order_RkKMzY6xtOhezV\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS016WTZ4dE9oZXpWIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tON2FjYVlFNmw0OSIsIm5vbmNlIjoiZDNiYzc5MWM3NjY5NGVkYzkwZmI0OGFlNDI3OThmZDYiLCJ0aW1lc3RhbXAiOjE3NjQxNTExNTcsImV4cCI6MTc2NDE1NDc1NywiaWF0IjoxNzY0MTUxMTU3fQ.h4Zhsw-2Zi7JBVBk---PJTbvMBSQIyHkQfLAmOII_X8\",\"response_hmac\":\"c6705d7924ab3efa47e875519aad9990de5e89cadb4397effd873cdd5817c441\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-26 15:29:17'),
(41, 186, 'pay_RkKO7PVVDJVacO', 'order_RkKO3XSEaQkrXy', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RkKO7PVVDJVacO\",\"razorpay_order_id\":\"order_RkKO3XSEaQkrXy\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS08zWFNFYVFrclh5IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tPN1BWVkRKVmFjTyIsIm5vbmNlIjoiZGE0ZDQxMWU1NWY5NWU0MjA3MjE5MWQ0ZTYzYTA5NjEiLCJ0aW1lc3RhbXAiOjE3NjQxNTEyMTAsImV4cCI6MTc2NDE1NDgxMCwiaWF0IjoxNzY0MTUxMjEwfQ.llTM8jv82JdRQiTZAYozcWn-rtWe6Rco5489TcA9sK4\",\"response_hmac\":\"fbbb612bc7d4eb3e7f8c617f591569dc534d929b7385da8c47c92156eae55179\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-26 15:30:10'),
(42, 187, 'pay_RkKPZcg6Ztf2uD', 'order_RkKPVo4z4Og0FB', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RkKPZcg6Ztf2uD\",\"razorpay_order_id\":\"order_RkKPVo4z4Og0FB\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS1BWbzR6NE9nMEZCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tQWmNnNlp0ZjJ1RCIsIm5vbmNlIjoiNzBmMDQ2YTY2N2E0ZGU2ZDM3NjU1YTNjNmI5ZTViN2QiLCJ0aW1lc3RhbXAiOjE3NjQxNTEyOTcsImV4cCI6MTc2NDE1NDg5NywiaWF0IjoxNzY0MTUxMjk3fQ.twwTESGGVPBNbN2TFUFSfROkASpR4o7Sn1BWUzABo8M\",\"response_hmac\":\"7f0575ebae486e3f1ffa5203b3f5f93330b27c92064035894c70db6a3c6b71c3\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-26 15:31:37'),
(43, 188, 'pay_RkKTm7fiVEbD51', 'order_RkKTZjgg3eiDs0', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RkKTm7fiVEbD51\",\"razorpay_order_id\":\"order_RkKTZjgg3eiDs0\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS1RaamdnM2VpRHMwIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tUbTdmaVZFYkQ1MSIsIm5vbmNlIjoiY2NlMmRmYzk1MWQ0YTUyNTQzOWJjNTRhNGI0Yzg4M2EiLCJ0aW1lc3RhbXAiOjE3NjQxNTE1NDEsImV4cCI6MTc2NDE1NTE0MSwiaWF0IjoxNzY0MTUxNTQxfQ.TJdSWj4_Pe3kZrI5zxtwFAsyn64nMfxb2nkGU3I1kNg\",\"response_hmac\":\"41026c0a803a6aa040c1107dda9da1ae7b95995af46517d110ad3e87545ad5c5\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-26 15:35:41'),
(44, 189, 'pay_RkKUj6rrqZJNWu', 'order_RkKUf2IfdZBQ5r', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RkKUj6rrqZJNWu\",\"razorpay_order_id\":\"order_RkKUf2IfdZBQ5r\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS1VmMklmZFpCUTVyIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tVajZycnFaSk5XdSIsIm5vbmNlIjoiN2E2YzM3NjM1MzY3NWQ2MzYwMTkwMDQ0ZTg0YWEzZjAiLCJ0aW1lc3RhbXAiOjE3NjQxNTE1ODYsImV4cCI6MTc2NDE1NTE4NiwiaWF0IjoxNzY0MTUxNTg2fQ.lo6QNbZ7ufkV6hCrwfpkAH02RA-_UnjuVuPqu0aCVlk\",\"response_hmac\":\"98c485246218b2ea76bd616151b427a1c7d5d539fa1ce48a3ec9df18d71be93a\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-26 15:36:26'),
(45, 327, 'pay_Rkq0N5APFbwRwJ', 'order_Rkpzz11hikhFZB', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_Rkq0N5APFbwRwJ\",\"razorpay_order_id\":\"order_Rkpzz11hikhFZB\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrcHp6MTFoaWtoRlpCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa3EwTjVBUEZid1J3SiIsIm5vbmNlIjoiYmViZWRlN2RhNjEzNjI1MzQ0OTc1N2U1ODZhOTEzZTkiLCJ0aW1lc3RhbXAiOjE3NjQyNjI1NDEsImV4cCI6MTc2NDI2NjE0MSwiaWF0IjoxNzY0MjYyNTQxfQ.Blo4IIYkjDF_pCd0qcKWEylnvnu_opnFCeB-PYVFMJw\",\"response_hmac\":\"281c429bfee7745659d8cbcc98d082596446f246409236b7036acf17ee3da4af\",\"gst_breakdown\":{\"base_amount\":3000,\"tax_amount\":540,\"tax_rate\":18,\"total_amount\":3540}}', '2025-11-27 22:25:41'),
(46, 190, 'pay_Rl3fOdY2eWijbS', 'order_Rl3fH7ofq1Omm7', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_Rl3fOdY2eWijbS\",\"razorpay_order_id\":\"order_Rl3fH7ofq1Omm7\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JsM2ZIN29mcTFPbW03IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SbDNmT2RZMmVXaWpiUyIsIm5vbmNlIjoiOTJhNzE2Mjg1YWE0N2EzZWJkOWJjZmE5OTQ0YWY2YmIiLCJ0aW1lc3RhbXAiOjE3NjQzMTA2ODIsImV4cCI6MTc2NDMxNDI4MiwiaWF0IjoxNzY0MzEwNjgyfQ.6lJy1hw06lzpBFqzMao-1u7JbVfj3kHwBuTiYLp4NFA\",\"response_hmac\":\"86561ba9e0803bf2d8269af9e6807c5893a68bbdcc30440d12b7ffe71d18ec16\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2025-11-28 11:48:02'),
(47, 178, 'pay_RlsJwa48N6cLBO', 'order_RlsJfiIhNkZICB', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_RlsJwa48N6cLBO\",\"razorpay_order_id\":\"order_RlsJfiIhNkZICB\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1Jsc0pmaUloTmtaSUNCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SbHNKd2E0OE42Y0xCTyIsIm5vbmNlIjoiY2VmNTI0ODBjNzZkNzQxMTI1MzlmYWNkZTIwZDg4YjkiLCJ0aW1lc3RhbXAiOjE3NjQ0ODkwMzYsImV4cCI6MTc2NDQ5MjYzNiwiaWF0IjoxNzY0NDg5MDM2fQ.lYIVB-UPD2WyEQrgd5GNdoB9C1b2oDyevZRHjicRsic\",\"response_hmac\":\"9b02c8b631111cc6f6b57e8c06ae105f05d3fb536621a73b97efa4eb108353de\",\"gst_breakdown\":{\"base_amount\":1000,\"tax_amount\":180,\"tax_rate\":18,\"total_amount\":1180}}', '2025-11-30 13:20:36'),
(48, 191, '4657024065', '4657024065', '', 'Cashfree', '{\"base_amount\":\"4375.00\",\"tax_amount\":\"787.50\",\"total_amount\":\"5162.50\"}', '2025-12-03 13:54:13'),
(49, 191, '4995601222', '4995601222', '', 'Cashfree', '{\"base_amount\":\"4375.00\",\"tax_amount\":\"787.50\",\"total_amount\":\"5162.50\"}', '2025-12-03 13:54:21'),
(50, 192, '4722551583', '4722551583', '', 'Cashfree', '{\"base_amount\":\"4375.00\",\"tax_amount\":\"787.50\",\"total_amount\":\"5162.50\"}', '2025-12-17 10:59:38'),
(51, 192, '5065251008', '5065251008', '', 'Cashfree', '{\"base_amount\":\"4375.00\",\"tax_amount\":\"787.50\",\"total_amount\":\"5162.50\"}', '2025-12-17 10:59:46'),
(52, 328, '4778685596', '4778685596', '', 'Cashfree', '{\"base_amount\":\"3000.00\",\"tax_amount\":\"540.00\",\"total_amount\":\"3540.00\"}', '2025-12-30 23:52:17'),
(53, 328, '5124997366', '5124997366', '', 'Cashfree', '{\"base_amount\":\"3000.00\",\"tax_amount\":\"540.00\",\"total_amount\":\"3540.00\"}', '2025-12-30 23:52:23'),
(54, 334, '5003652110', '5003652110', '', 'Cashfree', '{\"base_amount\":\"2000.00\",\"tax_amount\":\"360.00\",\"total_amount\":\"2360.00\"}', '2026-02-15 14:12:22'),
(55, 334, '5360439656', '5360439656', '', 'Cashfree', '{\"base_amount\":\"2000.00\",\"tax_amount\":\"360.00\",\"total_amount\":\"2360.00\"}', '2026-02-15 14:12:43'),
(56, 193, 'pay_SOOdaxJRZTJF47', 'order_SOOdLQR3fwspnp', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_SOOdaxJRZTJF47\",\"razorpay_order_id\":\"order_SOOdLQR3fwspnp\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1NPT2RMUVIzZndzcG5wIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9TT09kYXhKUlpUSkY0NyIsIm5vbmNlIjoiMjA4M2M3MTBkOTM4Y2MxM2YzNmM5NDE3MDdlZTA4YTEiLCJ0aW1lc3RhbXAiOjE3NzI4OTk4NTgsImV4cCI6MTc3MjkwMzQ1OCwiaWF0IjoxNzcyODk5ODU4fQ.TFPyRFs9RkWk9jgCcY7-K3sJyk0EJh2OKmNetTQTUFc\",\"response_hmac\":\"d08884dbb06396ba63910ce92fe14e37fc852892ef0fdd0c81248519b4e5de7b\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2026-03-07 21:40:58'),
(57, 194, 'pay_SOOgLt66g8kucv', 'order_SOOg1M8sZ7P0az', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_SOOgLt66g8kucv\",\"razorpay_order_id\":\"order_SOOg1M8sZ7P0az\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1NPT2cxTThzWjdQMGF6IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9TT09nTHQ2Nmc4a3VjdiIsIm5vbmNlIjoiYzliYmJlYzAwZWI3YTRmZGViNGM2YzAzYmQwMGE3MWUiLCJ0aW1lc3RhbXAiOjE3NzI4OTk5MzksImV4cCI6MTc3MjkwMzUzOSwiaWF0IjoxNzcyODk5OTM5fQ.DmKgVGKgQFFvxU427wUCwVejEy43nPCnfXAvsKNgBMU\",\"response_hmac\":\"fc454e5852f93942a9bb1fcf2b9cea6a09539509f0ae419c6520fc0527e5ee90\",\"gst_breakdown\":{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}}', '2026-03-07 21:42:19'),
(58, 340, 'pay_SPTpWV5EDwv5fh', 'order_SPTon0SnLjjvao', '', 'Razorpay', '{\"razorpay_payment_id\":\"pay_SPTpWV5EDwv5fh\",\"razorpay_order_id\":\"order_SPTon0SnLjjvao\",\"response_token\":\"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1NQVG9uMFNuTGpqdmFvIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9TUFRwV1Y1RUR3djVmaCIsIm5vbmNlIjoiYjgyMTQ1MzcyN2VkNzkwNGZjNmYzZTdlNTJlMjI4ZDQiLCJ0aW1lc3RhbXAiOjE3NzMxMzYzOTYsImV4cCI6MTc3MzEzOTk5NiwiaWF0IjoxNzczMTM2Mzk2fQ.AoFZt_Ekp1xehIXnmcV0TNlsSEmSPjq-Ycq4n9k40ec\",\"response_hmac\":\"3b7cb282b36c1d6ff8808c96b3a906041b4c8257e5dd98d8eb873e7055ddb064\",\"gst_breakdown\":{\"base_amount\":1500,\"tax_amount\":270,\"tax_rate\":18,\"total_amount\":1770}}', '2026-03-10 15:23:16'),
(59, 335, '5139265053', '5139265053', '', 'Cashfree', '{\"base_amount\":\"2000.00\",\"tax_amount\":\"360.00\",\"total_amount\":\"2360.00\"}', '2026-03-10 18:02:15'),
(60, 335, '5502003872', '5502003872', '', 'Cashfree', '{\"base_amount\":\"2000.00\",\"tax_amount\":\"360.00\",\"total_amount\":\"2360.00\"}', '2026-03-10 18:02:23');

-- --------------------------------------------------------

--
-- Table structure for table `password_reset_tokens`
--

CREATE TABLE `password_reset_tokens` (
  `id` int(10) UNSIGNED NOT NULL,
  `email` varchar(255) NOT NULL,
  `token` varchar(10) NOT NULL,
  `created_at` datetime NOT NULL,
  `expires_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

-- --------------------------------------------------------

--
-- Table structure for table `payment_periods`
--

CREATE TABLE `payment_periods` (
  `id` int(11) NOT NULL,
  `user_id` int(11) NOT NULL,
  `project_order_id` int(11) NOT NULL,
  `payment_date` date NOT NULL,
  `last_payment_date` date DEFAULT NULL,
  `payment_status` varchar(50) NOT NULL,
  `amount` decimal(10,2) NOT NULL,
  `currency` varchar(10) DEFAULT 'INR',
  `hold_note` text DEFAULT NULL,
  `label` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `payment_periods`
--

INSERT INTO `payment_periods` (`id`, `user_id`, `project_order_id`, `payment_date`, `last_payment_date`, `payment_status`, `amount`, `currency`, `hold_note`, `label`) VALUES
(163, 53, 41, '2025-06-20', '2025-06-20', 'success', 1300.00, 'INR', NULL, '1st Weeks Payment'),
(164, 53, 41, '2025-06-27', '2025-07-04', 'success', 1300.00, 'INR', NULL, '2st Weeks Payment'),
(165, 53, 41, '2025-07-04', '2025-07-22', 'success', 1300.00, 'INR', NULL, '3st Weeks Payment'),
(166, 53, 41, '2025-07-11', '2025-07-15', 'success', 1300.00, 'INR', NULL, '4st Weeks Payment'),
(167, 53, 41, '2025-07-18', '2025-08-10', 'success', 1300.00, 'INR', NULL, '5st Weeks Payment'),
(168, 53, 41, '2025-07-25', '2025-09-15', 'success', 1300.00, 'INR', NULL, '6st Weeks Payment'),
(169, 53, 41, '2025-08-01', '2025-10-15', 'success', 1300.00, 'INR', NULL, '7st Weeks Payment'),
(170, 53, 41, '2025-08-08', '2025-10-15', 'success', 1300.00, 'INR', NULL, '8st Weeks Payment'),
(171, 53, 41, '2025-08-15', '2025-10-15', 'success', 1300.00, 'INR', NULL, '9st Weeks Payment'),
(172, 53, 41, '2025-08-22', '2025-11-06', 'success', 1300.00, 'INR', NULL, '10st Weeks Payment'),
(173, 56, 42, '2025-06-27', '2025-07-02', 'success', 1500.00, 'INR', NULL, '1st Days Payment'),
(174, 56, 42, '2025-06-28', '2025-07-05', 'success', 1500.00, 'INR', NULL, '2st Days Payment'),
(175, 56, 43, '2025-07-06', '2025-07-08', 'success', 2000.00, 'INR', NULL, '1st Days Payment'),
(176, 58, 44, '2025-07-08', '2025-07-09', 'success', 2500.00, 'INR', NULL, '1st Days Payment'),
(177, 58, 44, '2025-07-09', '2025-07-14', 'success', 2500.00, 'INR', NULL, '2st Days Payment'),
(178, 56, 45, '2025-07-10', '2025-11-30', 'success', 1180.00, 'INR', NULL, '1st Days Payment'),
(179, 51, 46, '2025-02-01', '2025-07-20', 'success', 4375.00, 'INR', NULL, '1st Weeks Payment'),
(180, 51, 46, '2025-02-08', '2025-07-20', 'success', 4375.00, 'INR', NULL, '2st Weeks Payment'),
(181, 51, 46, '2025-02-15', '2025-11-17', 'success', 5162.50, 'INR', NULL, '3st Weeks Payment'),
(182, 51, 46, '2025-02-22', '2025-11-21', 'success', 5162.50, 'INR', NULL, '4st Weeks Payment'),
(183, 51, 46, '2025-03-01', '2025-07-20', 'success', 4375.00, 'INR', NULL, '5st Weeks Payment'),
(184, 51, 46, '2025-03-08', '2025-11-17', 'success', 5162.50, 'INR', NULL, '6st Weeks Payment'),
(185, 51, 46, '2025-03-15', '2025-11-26', 'success', 5162.50, 'INR', NULL, '7st Weeks Payment'),
(186, 51, 46, '2025-03-22', '2025-11-26', 'success', 5162.50, 'INR', NULL, '8st Weeks Payment'),
(187, 51, 46, '2025-03-29', '2025-11-26', 'success', 5162.50, 'INR', NULL, '9st Weeks Payment'),
(188, 51, 46, '2025-04-05', '2025-11-26', 'success', 5162.50, 'INR', NULL, '10st Weeks Payment'),
(189, 51, 46, '2025-04-12', '2025-11-26', 'success', 5162.50, 'INR', NULL, '11st Weeks Payment'),
(190, 51, 46, '2025-04-19', '2025-11-28', 'success', 5162.50, 'INR', NULL, '12st Weeks Payment'),
(191, 51, 46, '2025-04-26', '2025-12-03', 'success', 5162.50, 'INR', NULL, '13st Weeks Payment'),
(192, 51, 46, '2025-05-03', '2025-12-17', 'success', 5162.50, 'INR', NULL, '14st Weeks Payment'),
(193, 51, 46, '2025-05-10', '2026-03-07', 'success', 5162.50, 'INR', NULL, '15st Weeks Payment'),
(194, 51, 46, '2025-05-17', '2026-03-07', 'success', 5162.50, 'INR', NULL, '16st Weeks Payment'),
(195, 56, 47, '2025-07-24', '2025-07-24', 'success', 2000.00, 'INR', NULL, '1st Days Payment'),
(196, 56, 47, '2025-07-25', '2025-07-28', 'success', 2000.00, 'INR', NULL, '2st Days Payment'),
(197, 56, 47, '2025-07-26', '2025-08-05', 'success', 2000.00, 'INR', NULL, '3st Days Payment'),
(198, 56, 48, '2025-08-08', '2025-11-10', 'success', 1180.00, 'INR', NULL, '1st Days Payment'),
(318, 61, 71, '2025-10-01', '2025-10-15', 'success', 4000.00, 'INR', NULL, '1st Days Payment'),
(319, 61, 71, '2025-10-02', '2025-10-15', 'success', 4000.00, 'INR', NULL, '2st Days Payment'),
(320, 56, 72, '2025-10-16', '2025-11-10', 'success', 2360.00, 'INR', NULL, '1st Days Payment'),
(327, 53, 75, '2025-11-27', '2025-11-27', 'success', 3540.00, 'INR', NULL, '1st Days Payment'),
(328, 53, 75, '2025-11-28', '2025-12-30', 'success', 3540.00, 'INR', NULL, '2st Days Payment'),
(332, 58, 77, '2026-02-07', '2026-02-08', 'pending', 500.00, 'INR', NULL, '1st Days Payment'),
(334, 53, 78, '2026-02-14', '2026-02-15', 'success', 2360.00, 'INR', NULL, '1st Months Payment'),
(335, 53, 78, '2026-03-14', '2026-03-10', 'success', 2360.00, 'INR', NULL, '2st Months Payment'),
(336, 53, 78, '2026-04-14', '2026-05-14', 'pending', 2000.00, 'INR', NULL, '3st Months Payment'),
(337, 53, 78, '2026-05-14', '2026-06-14', 'pending', 2000.00, 'INR', NULL, '4st Months Payment'),
(338, 53, 78, '2026-06-14', '2026-07-14', 'pending', 2000.00, 'INR', NULL, '5st Months Payment'),
(340, 56, 79, '2026-03-10', '2026-03-10', 'success', 1770.00, 'INR', '', 'ist'),
(341, 56, 79, '2026-03-10', '2026-03-31', 'pending', 1500.00, 'INR', '', '2nd paymnet'),
(342, 56, 80, '2026-03-18', '2026-03-19', 'pending', 1000.00, 'INR', NULL, '1st Days Payment'),
(343, 56, 80, '2026-03-19', '2026-03-20', 'pending', 1000.00, 'INR', NULL, '2st Days Payment');

-- --------------------------------------------------------

--
-- Table structure for table `payment_security_keys`
--

CREATE TABLE `payment_security_keys` (
  `id` int(10) UNSIGNED NOT NULL,
  `key_name` varchar(50) NOT NULL,
  `key_value` varchar(255) NOT NULL,
  `is_active` tinyint(1) NOT NULL DEFAULT 1,
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `payment_security_keys`
--

INSERT INTO `payment_security_keys` (`id`, `key_name`, `key_value`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 'jwt_secret', 'fafe93d3f6bfeeed1a4d2f229b476f693cd36e6c5f598e69615381424d276957', 1, '2025-05-16 10:45:22', NULL),
(2, 'hmac_secret', '45dfc5fcd1cabe22cf49e46f4470a8509e924bbce2f732d7a508c72780a4362a', 1, '2025-05-16 10:45:22', NULL);

-- --------------------------------------------------------

--
-- Table structure for table `phone_otp_verification`
--

CREATE TABLE `phone_otp_verification` (
  `id` int(10) UNSIGNED NOT NULL,
  `phone` varchar(20) NOT NULL,
  `otp` varchar(10) NOT NULL,
  `created_at` datetime NOT NULL,
  `expires_at` datetime NOT NULL,
  `is_verified` tinyint(1) NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `phone_otp_verification`
--

INSERT INTO `phone_otp_verification` (`id`, `phone`, `otp`, `created_at`, `expires_at`, `is_verified`) VALUES
(1, '6205912428', '145084', '2025-06-23 13:34:07', '2025-06-23 13:44:07', 0),
(2, '7085276770', '283633', '2025-06-26 20:50:53', '2025-06-26 21:00:53', 0),
(8, '8974076241', '831508', '2025-09-04 14:33:52', '2025-09-04 14:43:52', 0);

-- --------------------------------------------------------

--
-- Table structure for table `portfolio_projects`
--

CREATE TABLE `portfolio_projects` (
  `id` int(10) UNSIGNED NOT NULL,
  `title` varchar(255) NOT NULL,
  `description` text DEFAULT NULL,
  `category` enum('web','app') NOT NULL DEFAULT 'web',
  `image_name` varchar(255) NOT NULL,
  `project_url` varchar(255) DEFAULT NULL,
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

-- --------------------------------------------------------

--
-- Table structure for table `portfolio_project_images`
--

CREATE TABLE `portfolio_project_images` (
  `id` int(10) UNSIGNED NOT NULL,
  `project_id` int(10) UNSIGNED NOT NULL,
  `image_name` varchar(255) NOT NULL,
  `is_primary` tinyint(1) NOT NULL DEFAULT 0,
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

-- --------------------------------------------------------

--
-- Table structure for table `product_categories`
--

CREATE TABLE `product_categories` (
  `id` int(10) UNSIGNED NOT NULL,
  `name` varchar(255) NOT NULL,
  `slug` varchar(255) NOT NULL,
  `description` text DEFAULT NULL,
  `image` varchar(255) DEFAULT NULL,
  `status` enum('active','inactive') DEFAULT 'active',
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `product_categories`
--

INSERT INTO `product_categories` (`id`, `name`, `slug`, `description`, `image`, `status`, `created_at`, `updated_at`) VALUES
(8, 'Gambling', 'gambling', 'make lottery or website ', NULL, 'active', '2025-06-05 09:20:59', NULL);

-- --------------------------------------------------------

--
-- Table structure for table `product_downloads`
--

CREATE TABLE `product_downloads` (
  `id` int(10) UNSIGNED NOT NULL,
  `order_id` int(10) UNSIGNED NOT NULL,
  `user_id` int(10) UNSIGNED NOT NULL,
  `product_id` int(10) UNSIGNED NOT NULL,
  `file_id` int(10) UNSIGNED NOT NULL,
  `download_token` varchar(255) NOT NULL,
  `ip_address` varchar(45) NOT NULL,
  `user_agent` text DEFAULT NULL,
  `downloaded_at` datetime NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `product_downloads`
--

INSERT INTO `product_downloads` (`id`, `order_id`, `user_id`, `product_id`, `file_id`, `download_token`, `ip_address`, `user_agent`, `downloaded_at`) VALUES
(2, 1, 54, 17, 11, 'b861a696947eb22c1321a57c7c632a92', '::1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36', '2025-09-28 21:18:11'),
(3, 1, 54, 17, 11, 'eb35f1ccf1aab4704e5add5ef16cdaac', '::1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36', '2025-09-28 21:25:12'),
(4, 1, 54, 17, 11, '4742de5c43c58e7e57f5c6ad6ae57446', '::1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36', '2025-09-28 21:28:26'),
(5, 1, 54, 17, 11, 'bf87800b128201b63ad416131d497a02', '::1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36', '2025-09-28 21:31:29'),
(6, 3, 54, 17, 11, 'c4c004ca76375c9dbe82c45be7286733', '::1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36', '2025-09-29 13:26:20');

-- --------------------------------------------------------

--
-- Table structure for table `product_files`
--

CREATE TABLE `product_files` (
  `id` int(10) UNSIGNED NOT NULL COMMENT 'Primary key',
  `product_id` int(10) UNSIGNED NOT NULL COMMENT 'Foreign key to source_code_products table',
  `file_name` varchar(255) DEFAULT NULL COMMENT 'Name of uploaded file (NULL for URL-based files)',
  `original_name` varchar(255) NOT NULL COMMENT 'Original name of the file or URL description',
  `file_path` varchar(500) DEFAULT NULL COMMENT 'Local file path (NULL for URL-based files)',
  `file_type` enum('source_code','documentation','database','additional','zip_archive','image','video','other') DEFAULT 'source_code' COMMENT 'Type/category of the file',
  `file_size` bigint(20) DEFAULT NULL COMMENT 'File size in bytes (NULL if unknown for URL-based files)',
  `created_at` datetime NOT NULL COMMENT 'Timestamp when record was created',
  `storage_type` enum('upload','url') NOT NULL DEFAULT 'upload' COMMENT 'Type of file storage: upload for local files, url for external links',
  `external_url` varchar(1000) DEFAULT NULL COMMENT 'External URL for files hosted elsewhere',
  `is_zip_archive` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Whether the file is a ZIP archive',
  `zip_extracted_path` varchar(500) DEFAULT NULL COMMENT 'Path where ZIP contents are extracted (if applicable)'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `product_files`
--

INSERT INTO `product_files` (`id`, `product_id`, `file_name`, `original_name`, `file_path`, `file_type`, `file_size`, `created_at`, `storage_type`, `external_url`, `is_zip_archive`, `zip_extracted_path`) VALUES
(12, 16, NULL, '11124_chicken_Road Game Source Code', NULL, 'zip_archive', NULL, '2025-11-19 22:37:36', 'url', 'https://www.mediafire.com/file/30dccbaayadywgk/1754917210_16_ChickenRoadarknox.zip/file', 0, NULL);

-- --------------------------------------------------------

--
-- Table structure for table `product_orders`
--

CREATE TABLE `product_orders` (
  `id` int(10) UNSIGNED NOT NULL,
  `order_number` varchar(50) NOT NULL,
  `user_id` int(10) UNSIGNED NOT NULL,
  `product_id` int(10) UNSIGNED NOT NULL,
  `product_title` varchar(255) NOT NULL,
  `price` decimal(10,2) NOT NULL,
  `payment_method` varchar(50) NOT NULL,
  `payment_status` enum('pending','completed','failed','refunded') DEFAULT 'pending',
  `transaction_id` varchar(255) DEFAULT NULL,
  `razorpay_order_id` varchar(255) DEFAULT NULL,
  `razorpay_payment_id` varchar(255) DEFAULT NULL,
  `order_status` enum('processing','completed','cancelled') DEFAULT 'processing',
  `download_expires_at` datetime DEFAULT NULL,
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `product_orders`
--

INSERT INTO `product_orders` (`id`, `order_number`, `user_id`, `product_id`, `product_title`, `price`, `payment_method`, `payment_status`, `transaction_id`, `razorpay_order_id`, `razorpay_payment_id`, `order_status`, `download_expires_at`, `created_at`, `updated_at`) VALUES
(22, 'ORD-20250606-84926D', 54, 15, 'Casino Website - Online Casino Platform', 10.00, 'razorpay', 'pending', NULL, 'order_QdfwnzOVolgAf1', NULL, 'processing', NULL, '2025-06-06 00:14:00', '2025-06-06 00:14:00'),
(23, 'ORD-20250606-80B4DD', 54, 15, 'Casino Website - Online Casino Platform', 10.00, 'razorpay', 'completed', 'pay_Qe0nU4R83GHM1G', 'order_Qe0nCu6DgTku0p', 'pay_Qe0nU4R83GHM1G', 'completed', '2026-06-06 20:38:02', '2025-06-06 20:37:28', '2025-06-06 20:38:02'),
(24, 'ORD-20250811-D75EE2', 54, 16, 'Chicken Road Game Source Code', 16999.00, 'razorpay', 'pending', NULL, 'order_R3zreXjDlDgRO7', NULL, 'processing', NULL, '2025-08-11 12:37:01', '2025-08-11 12:37:03');

-- --------------------------------------------------------

--
-- Table structure for table `project_orders`
--

CREATE TABLE `project_orders` (
  `id` int(11) NOT NULL,
  `user_id` int(11) NOT NULL,
  `project_name` varchar(255) NOT NULL,
  `project_purpose` text DEFAULT NULL,
  `project_status` varchar(50) NOT NULL,
  `hold_note` text DEFAULT NULL,
  `project_start_date` date NOT NULL,
  `project_end_date` date NOT NULL,
  `project_price` decimal(10,2) DEFAULT NULL,
  `mode_of_payment` varchar(50) DEFAULT NULL,
  `custom_payment_method` varchar(255) DEFAULT NULL,
  `payment_structure` text DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `project_orders`
--

INSERT INTO `project_orders` (`id`, `user_id`, `project_name`, `project_purpose`, `project_status`, `hold_note`, `project_start_date`, `project_end_date`, `project_price`, `mode_of_payment`, `custom_payment_method`, `payment_structure`, `created_at`) VALUES
(41, 53, 'DIAMOND MAX V2', 'This project is buit on Android studio. For personal usage update in play store.\r\n\r\n1. Update in admin panel\r\n2. App change \r\n3. api improve \r\n4. Features.\r\n1.Refer System + Daily Check In\r\n2.Games (Gamezop + Mgl Games + Qurika)\r\n3.Survey + Offerwall \r\n4.Add Blog Post + Watch Video\r\n5.Fitness Steps Counter + Automatic Ads Show', 'success', '', '2025-06-20', '2025-08-31', 13000.00, 'cash', '', 'Afeter completing each of the tasks then user have you pay the amount.', '2025-06-20 06:48:32'),
(42, 56, 'Spartiit', 'Project update ', 'active', '', '2025-06-27', '2025-06-28', 3000.00, 'upi', '', 'After the payment is done then we can give the the full access', '2025-06-26 19:20:04'),
(43, 56, 'SparkIIT Web Virus Fix ', 'To fix the issues in the website ', 'active', '', '2025-07-06', '2025-07-08', 2000.00, 'upi', '', 'Pay After work', '2025-07-07 07:58:06'),
(44, 58, 'Jagaran Daily news Website Optimization ', 'To optimise wordpress website on a VPS server \r\n1. Jagarandaily.com\r\n2. Jagarantripura.com\r\n3.jagaransamachar.com', 'active', '', '2025-07-08', '2025-07-12', 5000.00, 'upi', '', 'After all the half payment we can proceed to next step.', '2025-07-09 09:54:48'),
(45, 56, 'SparkIIT Audit 2.0', 'To fix the error and to some miner changes in the website', 'success', '', '2025-07-10', '2025-07-12', 1000.00, 'upi', '', 'Work is done now client have to pay', '2025-07-11 15:56:37'),
(46, 51, 'Score Plus', 'To make a app and website  for the coaching institute.', 'success', '', '2025-02-01', '2025-09-30', 70000.00, 'upi', '', 'Each week after complication of a task in the app', '2025-07-17 10:54:05'),
(47, 56, 'LMS Portal CodeIgniter 3', 'to make a new LMS platform which stand out the needs of simplicity and lightweight framework', 'active', '', '2025-07-24', '2025-07-27', 6000.00, 'upi', '', 'Half Ist then start the project', '2025-07-24 12:05:36'),
(48, 56, 'EVOLVIX LMS', 'LMS Platfrom', 'success', '', '2025-08-08', '2025-09-23', 1000.00, 'upi', '', 'the Payment is taken for the extra features and the service we provide from the web portal', '2025-08-23 04:52:36'),
(71, 61, 'nazzakat', 'To built a ecommerce website', 'success', '', '2025-10-01', '2025-10-12', 8000.00, 'cash', '', 'UPI', '2025-10-15 16:25:22'),
(72, 56, 'VPS setup & web optimizes', 'To make solve the errors from the website and fix the issues in the site', 'success', '', '2025-10-16', '2025-10-22', 2000.00, 'upi', '', 'after the work is doen user have to pay ', '2025-10-19 06:26:58'),
(75, 53, 'VPN', 'To prepare a vpn app', 'success', '', '2025-11-27', '2025-12-31', 6000.00, 'upi', '', '50 % paymnet', '2025-11-27 16:49:17'),
(77, 58, 'Ecommerce Fast2 SMS Plagin', 'Remaining 500 Rs out of 2000 rs ', 'active', '', '2026-02-07', '2026-02-14', 500.00, 'upi', '', 'payment Remaining', '2026-02-14 08:48:34'),
(78, 53, 'Quiz Application ', 'to make a application with reward biased application', 'active', '', '2026-02-14', '2026-06-14', 10000.00, 'upi', '', '5 month perods', '2026-02-14 17:06:38'),
(79, 56, 'SparkIIT Instructor remove ', 'To Modify the Web Site Remove the Instructor ', 'active', '', '2026-02-22', '2026-03-01', 3000.00, 'upi', '', 'On UPI', '2026-02-28 17:23:53'),
(80, 56, 'SPARKIIT Certificate System', 'To make a SPARKIIT Certificate System', 'active', '', '2026-03-18', '2026-03-31', 2000.00, 'upi', '', 'SPARKIIT Certificate System', '2026-03-18 12:43:26');

-- --------------------------------------------------------

--
-- Table structure for table `razorpay_orders`
--

CREATE TABLE `razorpay_orders` (
  `id` int(10) UNSIGNED NOT NULL,
  `order_id` varchar(255) NOT NULL,
  `user_id` int(11) NOT NULL,
  `payment_id` int(11) DEFAULT NULL,
  `amount` decimal(10,2) NOT NULL COMMENT 'Total amount including GST',
  `gst_breakdown` text DEFAULT NULL,
  `status` varchar(50) NOT NULL DEFAULT 'created',
  `request_token` varchar(255) DEFAULT NULL,
  `request_hmac` varchar(255) DEFAULT NULL,
  `response_token` varchar(255) DEFAULT NULL,
  `response_hmac` varchar(255) DEFAULT NULL,
  `nonce` varchar(64) DEFAULT NULL,
  `token_expiry` datetime DEFAULT NULL,
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `razorpay_orders`
--

INSERT INTO `razorpay_orders` (`id`, `order_id`, `user_id`, `payment_id`, `amount`, `gst_breakdown`, `status`, `request_token`, `request_hmac`, `response_token`, `response_hmac`, `nonce`, `token_expiry`, `created_at`, `updated_at`) VALUES
(33, 'order_QdfwnzOVolgAf1', 54, NULL, 3.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjMwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NDIxNmE4NDk2Y2MiLCJub25jZSI6IjMxZTY2OThmYTcxOTkzM2QwNDQ4NzM2MGE2NjBkZTk1IiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzQ5MTY1MjQwLCJpYXQiOjE3NDkxNjE2NDB9.6', 'd722268fde64372b33f7b6372720ea95cd20bda3e9c034493aac3fb763bdae97', NULL, NULL, '31e6698fa719933d04487360a660de95', '2025-06-06 01:14:00', '2025-06-06 00:14:00', NULL),
(34, 'order_Qe0nCu6DgTku0p', 54, NULL, 3.54, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjM1NCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NDMzNTY4MGI3NTYiLCJub25jZSI6ImQxZjUyNmI4NTk1NWE2YTFjMGU2NzM1N2FhMzAyMmZmIiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzQ5MjM4NjQ4LCJpYXQiOjE3NDkyMzUwNDh9.R', '200c1d65becd9cc7eedb31c4fcb5119edd9805195c6e893c2e7f5f545c6cd004', NULL, NULL, 'd1f526b85955a6a1c0e67357aa3022ff', '2025-06-06 21:37:29', '2025-06-06 20:37:29', NULL),
(35, 'order_QeKjl5Pgfgc9Ff', 54, NULL, 100.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEwMDAwLCJjdXJyZW5jeSI6IklOUiIsInJlY2VpcHQiOiJvcmRlcl9yY3B0aWRfNjg0NDQ3YzQ3ZGQ0OCIsIm5vbmNlIjoiNzlmMjEwNmJhZGYyNzk3YWJmMWRjZWIzMDNjZDQ2MjgiLCJ1c2VyX2lkIjoiNTQiLCJleHAiOjE3NDkzMDg4ODQsImlhdCI6MTc0OTMwNTI4NH', '9e5576ee670608f18dfd01e0384db54b4709438f6d1f31254e011378cdd61749', NULL, NULL, '79f2106badf2797abf1dceb303cd4628', '2025-06-07 17:08:06', '2025-06-07 16:08:06', NULL),
(36, 'order_QiyiAfPBhrDryD', 53, NULL, 1250.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEyNTAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NTNjMTNiNDQ3YmMiLCJub25jZSI6IjFiYTYyMmM2M2IzYzhhZWZmOWY0ZGNjMzE3MjExZjk4IiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzUwMzIzMDE5LCJpYXQiOjE3NTAzMTk0MT', 'f5b5c3dc467cc9543df85b9a15e67a2a09a7cb23e0feb4924b4122a6d9311771', NULL, NULL, '1ba622c63b3c8aeff9f4dcc317211f98', '2025-06-19 10:50:20', '2025-06-19 09:50:20', NULL),
(37, 'order_QiykubJ01S5uIk', 53, NULL, 1250.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEyNTAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NTNjMWQ2ZTljZTUiLCJub25jZSI6IjFkZmE5ODdkOTg5NmM4ODYzYTM4NzhjODFhNTFiODA1IiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzUwMzIzMTc0LCJpYXQiOjE3NTAzMTk1Nz', '6081c457d65920806f7728abfd23b94737ae92532510899981872a1ad77c0fdf', NULL, NULL, '1dfa987d9896c8863a3878c81a51b805', '2025-06-19 10:52:56', '2025-06-19 09:52:56', NULL),
(38, 'order_QjVSw9YYf5WHTo', 53, NULL, 1300.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEzMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NTU4M2NmNGVkODIiLCJub25jZSI6Ijg2MTYxNDA0NDMwMmZiODJlM2Q1YTYzNGFmNTA3NWQwIiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzUwNDM4MzY3LCJpYXQiOjE3NTA0MzQ3Nj', '96a50ec23363c6d80ca4ad627b6470b28687204783d34a4af62383452f9b97a2', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FqVlN3OVlZZjVXSFRvIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RalZUaDlLYWRiQm1mRiIsIm5vbmNlIjoiODYxNjE0MDQ0MzAyZmI4MmUzZDVhNjM0YWY1MDc1ZDAiLCJ0aW1lc3RhbXAiOjE3NTA0MzQ4MjYsImV4cCI6MTc1MD', '59890aa7a0ebb7c23dc8ec4e17c4d922fce46324458bf4cccecec1b02bb30a3b', '861614044302fb82e3d5a634af5075d0', '2025-06-20 18:52:48', '2025-06-20 17:52:48', '2025-06-20 17:53:46'),
(39, 'order_QlwE99jcLoFEno', 56, NULL, 1500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjE1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NWQ5ZGJiMDUxMjQiLCJub25jZSI6IjY4ODU0OTc2YjM5MTVjN2E2YTdiN2FlYTQyYTAzMmViIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUwOTY5MjkxLCJpYXQiOjE3NTA5NjU2OT', '008145861bb2bf8dfd21cc10b50fc931d6b326c265a2b6e62c230518d12f6f1e', NULL, NULL, '68854976b3915c7a6a7b7aea42a032eb', '2025-06-26 22:21:32', '2025-06-26 21:21:32', NULL),
(40, 'order_QoCx0IPXfMxQS0', 56, NULL, 1500.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjE1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NjUyZDkwZDBlODEiLCJub25jZSI6Ijc5OWFkYWE3NWY5ZGM1MDA0OWIxNmUxZjZmZTA5MjNhIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUxNDY0ODY0LCJpYXQiOjE3NTE0NjEyNj', '9d8f150b5c5447627f4f9a151228fb15e85acb00ea7f575b34bc2b753a99101d', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FvQ3gwSVBYZk14UVMwIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rb0N5bzkyWVBiVWc0TSIsIm5vbmNlIjoiNzk5YWRhYTc1ZjlkYzUwMDQ5YjE2ZTFmNmZlMDkyM2EiLCJ0aW1lc3RhbXAiOjE3NTE0NjEzODQsImV4cCI6MTc1MT', 'c5e7fecb2f0114001a73aeecdcb9c1988ab4cbc61cbed860032a1f1bcbe1a8ee', '799adaa75f9dc50049b16e1f6fe0923a', '2025-07-02 16:01:06', '2025-07-02 15:01:06', '2025-07-02 15:03:04'),
(41, 'order_QotWX6IY1Zndna', 53, NULL, 1300.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEzMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4Njc3NzM2ZThlOGMiLCJub25jZSI6IjRkOTRiNGYyMjQ0Mzk0YjVjZjZjYjI5ZTcyY2Y2MzcyIiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzUxNjE0NzkwLCJpYXQiOjE3NTE2MTExOT', '950f52c62fb12f7f5705c8ccf1892e5ca8ad3cdcd88d18b23b1854b7c5175262', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FvdFdYNklZMVpuZG5hIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rb3RYejhzb2RIazZCMSIsIm5vbmNlIjoiNGQ5NGI0ZjIyNDQzOTRiNWNmNmNiMjllNzJjZjYzNzIiLCJ0aW1lc3RhbXAiOjE3NTE2MTEyODgsImV4cCI6MTc1MT', 'a54bb8d7b37fd6b32d36a090ae0124fc464f805cf8d2b9090110eef258984b82', '4d94b4f2244394b5cf6cb29e72cf6372', '2025-07-04 09:39:52', '2025-07-04 08:39:52', '2025-07-04 08:41:28'),
(42, 'order_QpLMKGgltaitLa', 56, NULL, 1500.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjE1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NjhmNjIwNjgyMjkiLCJub25jZSI6ImRkMDEwOTNjZDQ4NTI4ZjA0MDZmOWI0MDljMjE0M2Q0IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUxNzEyODE2LCJpYXQiOjE3NTE3MDkyMT', '2cc4143bccc8e7a8be4c5d3c1a05613eeace3775bffb64282449f18a9e7200b7', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FwTE1LR2dsdGFpdExhIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RcExNZTJBUWRxYTlmWiIsIm5vbmNlIjoiZGQwMTA5M2NkNDg1MjhmMDQwNmY5YjQwOWMyMTQzZDQiLCJ0aW1lc3RhbXAiOjE3NTE3MDkyNTEsImV4cCI6MTc1MT', 'daa178291c039d347b34115e5c5f04550490ec5d9f28e916d04cc9abe87638ab', 'dd01093cd48528f0406f9b409c2143d4', '2025-07-05 12:53:37', '2025-07-05 11:53:37', '2025-07-05 11:54:11'),
(43, 'order_QqVjHodZYpzwDM', 56, NULL, 2000.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmNkOWFjYTQ2NzgiLCJub25jZSI6IjA4MWMxYzU0ZDNiNmIwZmE3MWNiMzg2NDU4Y2E4MWY1IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUxOTY3Njc2LCJpYXQiOjE3NTE5NjQwNz', 'ae18a5b249ede79dde1e052ae9e5fb35a0e09c7e09ab3bd3b317063cfdc719f8', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1FxVmpIb2RaWXB6d0RNIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RcVZqZkR4NXpLazczOCIsIm5vbmNlIjoiMDgxYzFjNTRkM2I2YjBmYTcxY2IzODY0NThjYTgxZjUiLCJ0aW1lc3RhbXAiOjE3NTE5NjQxMTQsImV4cCI6MTc1MT', '65b6bde3a4953bb50305a7b25c77d040bf9b30ff7994f89a83e7b77b9fa87412', '081c1c54d3b6b0fa71cb386458ca81f5', '2025-07-08 11:41:18', '2025-07-08 10:41:18', '2025-07-08 10:41:54'),
(44, 'order_Qqw2tqhlo6d8RE', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0M2IwYTY2MWYiLCJub25jZSI6IjYyYTNjMTliMTkxMGMwNTA5ZjQ2ODJmODUwOGQ0OTZkIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwMzUyLCJpYXQiOjE3NTIwNTY3NT', '26b015081c2fe2925777a9e10fe5691b8d4da67ee4525faf9a25b7170bce2473', NULL, NULL, '62a3c19b1910c0509f4682f8508d496d', '2025-07-09 13:25:54', '2025-07-09 12:25:54', NULL),
(45, 'order_Qqw3Fw8u7Q01Zm', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0M2M1ZGI4YTIiLCJub25jZSI6ImU3NzVhZGQyYmU3MTcxMTM3NDA1Y2FjOTUwMzM1M2FhIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwMzczLCJpYXQiOjE3NTIwNTY3Nz', 'e14af4be9b096626e7b09164f3ea348fc3d8d266ea2c79748952ac6ed2d88045', NULL, NULL, 'e775add2be7171137405cac9503353aa', '2025-07-09 13:26:14', '2025-07-09 12:26:14', NULL),
(46, 'order_Qqw3VO5MFYydns', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0M2Q0MDVlNDMiLCJub25jZSI6IjA2YTY4MWUzMGE5MTQwM2M0YmMzMGUzMGI3ZjRlMTk4IiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwMzg4LCJpYXQiOjE3NTIwNTY3OD', 'df4e5cd6530100e7b90f6ea69fb9bf37e9b40edcb63a2049266a701e5d7b6591', NULL, NULL, '06a681e30a91403c4bc30e30b7f4e198', '2025-07-09 13:26:28', '2025-07-09 12:26:28', NULL),
(47, 'order_Qqw3ZfQinRImDR', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0M2Q3ZjQwZTQiLCJub25jZSI6Ijc0ZWYxYjNiNjQ3Zjg2MDczMzQyOGE3NzMxZjhlNjU1IiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwMzkxLCJpYXQiOjE3NTIwNTY3OT', '6cc193416d69ba1be5f6abcbeeb19fb856663f1a12191813add7509f398db1ac', NULL, NULL, '74ef1b3b647f860733428a7731f8e655', '2025-07-09 13:26:32', '2025-07-09 12:26:32', NULL),
(48, 'order_QqwCFl65D9IKGM', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0NWM0ZTViZDciLCJub25jZSI6IjFjYTdjOWI5ODQ0N2M1ZjVmOTIxNzkyMjhiNmQzMDBjIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwODg0LCJpYXQiOjE3NTIwNTcyOD', '9844bc3f528661d0ab9d2a73b764bd4925f6f19e60a436aa2323603117fe5fb5', NULL, NULL, '1ca7c9b98447c5f5f92179228b6d300c', '2025-07-09 13:34:45', '2025-07-09 12:34:45', NULL),
(49, 'order_QqwCgX4uNDKYpF', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0NWRkNzJlZTAiLCJub25jZSI6IjcyZWE1ZDE5ZTMzYTBiMmI4NGU5NTY2MDVhZjc4MWZmIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwOTA5LCJpYXQiOjE3NTIwNTczMD', 'c7e6c1acc0d796745f4f9f96b174c698dea14ec0f91ea9470f57f2e13f80d8cb', NULL, NULL, '72ea5d19e33a0b2b84e956605af781ff', '2025-07-09 13:35:10', '2025-07-09 12:35:10', NULL),
(50, 'order_QqwDCeCrslqw8E', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0NWZhZDMxZmQiLCJub25jZSI6ImRhOTIzMzRmYjcxZTMwNjQyMzQ4YTAwNDQ3NTcxZWZmIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYwOTM4LCJpYXQiOjE3NTIwNTczMz', 'de2789ad696abf9e42955a09783317f988091305c4d4f6852a9a03da928df75d', NULL, NULL, 'da92334fb71e30642348a00447571eff', '2025-07-09 13:35:39', '2025-07-09 12:35:39', NULL),
(51, 'order_QqwFqYg8XCNCtH', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NmU0NjkxMTRjZWIiLCJub25jZSI6ImU2OTM5MDcyMmM0NzI0NTIwMWVlYTExYWM2ODdkOGRkIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyMDYxMDg5LCJpYXQiOjE3NTIwNTc0OD', 'f2a0829f57f593c0dfb4b78715945d4d54c7c1560a7e25b6f2653e45917c2363', NULL, NULL, 'e69390722c47245201eea11ac687d8dd', '2025-07-09 13:38:09', '2025-07-09 12:38:09', NULL),
(52, 'order_Qsu0MjZ4O8ofSM', 58, NULL, 2500.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NzRkMTY1ZDlkNmMiLCJub25jZSI6IjA0OGQ4NWNlYjA1Mzk5NGE3ODQwZjczYjMyNTRmYzUyIiwidXNlcl9pZCI6IjU4IiwiZXhwIjoxNzUyNDg5ODQ1LCJpYXQiOjE3NTI0ODYyND', '0c4aaf49e1719d2fada33ab0286d90efb33ad2bb05ee2f96ba94a95d6e042006', NULL, NULL, '048d85ceb053994a7840f73b3254fc52', '2025-07-14 12:44:07', '2025-07-14 11:44:07', NULL),
(53, 'order_QtPktJo3bybSHK', 53, NULL, 1300.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEzMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4NzY4NjJhOTNhN2MiLCJub25jZSI6IjZjOTU5NzU4ZGYzODJkMzBlMjcxNGExMzQ0OTJhYWIyIiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzUyNjAxNjU4LCJpYXQiOjE3NTI1OTgwNT', '56df01b91bc8dc44613c5b79a86b71a94d97564c78a5954e9bac012c953c1e70', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F0UGt0Sm8zYnliU0hLIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9RdFBsQmRlWTV6N2oyTiIsIm5vbmNlIjoiNmM5NTk3NThkZjM4MmQzMGUyNzE0YTEzNDQ5MmFhYjIiLCJ0aW1lc3RhbXAiOjE3NTI1OTgxMDcsImV4cCI6MTc1Mj', 'ebecd3af3e94b80df7218f6d801a189ec2b2729fb89c34e23731f91797f1900f', '6c959758df382d30e2714a134492aab2', '2025-07-15 19:47:39', '2025-07-15 18:47:39', '2025-07-15 18:48:27'),
(54, 'order_QvMgynla2EvmR4', 51, NULL, 4375.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjQzNzUwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4N2QwNWNmYzUwYjkiLCJub25jZSI6IjQyYWI5MGIzNDZlMTg4N2ZmN2NjNGU3YzcyMDk0M2Y2IiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzUzMDI3NTUxLCJpYXQiOjE3NTMwMjM5NT', '9dd74e8f3123791981f41bfd900a4026838439a4967b3618e5e45c117b458bd8', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F2TWd5bmxhMkV2bVI0IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rdk1oUUsxOUJNbG1IbyIsIm5vbmNlIjoiNDJhYjkwYjM0NmUxODg3ZmY3Y2M0ZTdjNzIwOTQzZjYiLCJ0aW1lc3RhbXAiOjE3NTMwMjQwMjAsImV4cCI6MTc1Mz', '238d61ad9d776c291dcd1e2f8c9ce6d640d88d9fbe4f0479287b777d022fef7d', '42ab90b346e1887ff7cc4e7c720943f6', '2025-07-20 18:05:53', '2025-07-20 17:05:53', '2025-07-20 17:07:00'),
(55, 'order_QwDKVzYMBX04RB', 53, NULL, 1300.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEzMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4N2ZkOWU5MmFjYWEiLCJub25jZSI6IjQ1NGNkYjg3MDVlNDUwM2FjNTBmZWY0YThmYjgwNzQ0IiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzUzMjEyOTIxLCJpYXQiOjE3NTMyMDkzMj', '42865bea0ce19891b3d186a99782233bdc3037c678b8d8ae328bfc653d7a1116', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F3REtWellNQlgwNFJCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rd0RLbHEzcThSZUhZZCIsIm5vbmNlIjoiNDU0Y2RiODcwNWU0NTAzYWM1MGZlZjRhOGZiODA3NDQiLCJ0aW1lc3RhbXAiOjE3NTMyMDkzNTMsImV4cCI6MTc1Mz', '3abd99391c237ff54f1166a6491893feff103b72a0e25e74c5f9cd2e2c83988f', '454cdb8705e4503ac50fef4a8fb80744', '2025-07-22 21:35:22', '2025-07-22 20:35:22', '2025-07-22 20:35:53'),
(56, 'order_QwzEdmX5iwSWmT', 56, NULL, 2000.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ODI2Y2U5MmQ3ZmEiLCJub25jZSI6IjAwMDIwNTMxZTg5ZDUwYzM3MDhmODZiZmIxNGM5Y2U5IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUzMzgxNjI1LCJpYXQiOjE3NTMzNzgwMj', '4ded59168349a31a7bc71a81c3713d9957741d8f28353b38ce48491a87d100b6', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F3ekVkbVg1aXdTV21UIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Rd3pGM012eU9ZWkYxRSIsIm5vbmNlIjoiMDAwMjA1MzFlODlkNTBjMzcwOGY4NmJmYjE0YzljZTkiLCJ0aW1lc3RhbXAiOjE3NTMzNzgwNjcsImV4cCI6MTc1Mz', '781608b3511287bdefcce701d8322dbf8e45ffd064e63e9ed23648ef5543d492', '00020531e89d50c3708f86bfb14c9ce9', '2025-07-24 20:27:06', '2025-07-24 19:27:06', '2025-07-24 19:27:47'),
(57, 'order_QyUdTumugUY5kt', 56, NULL, 2000.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ODc3MWMyNzdmN2MiLCJub25jZSI6ImM5MjAwOWZlY2MxOThjZWEzMTBlYjhmMmUyZTYwN2U5IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUzNzEwNTQ2LCJpYXQiOjE3NTM3MDY5ND', 'db4c3ffd0c0ec94d61d6ef4dbbb41db44a5bcacffd22a35e0922fe1077f4a8c5', NULL, NULL, 'c92009fecc198cea310eb8f2e2e607e9', '2025-07-28 15:49:07', '2025-07-28 14:49:07', NULL),
(58, 'order_QyUhxvBVSJMwu7', 56, NULL, 2000.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ODc3MmMxYzZkMGIiLCJub25jZSI6ImExYTYwYzEzYWU1MDExZTVkZTdmNzM0NWZmYWVmNDRmIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUzNzEwODAxLCJpYXQiOjE3NTM3MDcyMD', 'a8c5be48751877ca047425398d97d062376cdad4e07f4c47be89d854909290ff', NULL, NULL, 'a1a60c13ae5011e5de7f7345ffaef44f', '2025-07-28 15:53:22', '2025-07-28 14:53:22', NULL),
(59, 'order_QyUi18EAuGMANo', 56, NULL, 2000.00, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ODc3MmM0Y2IyZmQiLCJub25jZSI6ImYzYThiNjVjZjhkYWQ5YzY3YTJlZmQxODQwNGJlZmI4IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUzNzEwODA0LCJpYXQiOjE3NTM3MDcyMD', '024d5fd4e34e15197270ee8e27f013f85293e167b159b809316cc90b5328ac84', NULL, NULL, 'f3a8b65cf8dad9c67a2efd18404befb8', '2025-07-28 15:53:25', '2025-07-28 14:53:25', NULL),
(60, 'order_QyUiKZY8VQxucb', 56, NULL, 2000.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ODc3MmQ2OTFlMWMiLCJub25jZSI6ImM1Y2E3MDA1YmMzZGYwNmE0MmRiZjFkNjBmNzBhODA5IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzUzNzEwODIyLCJpYXQiOjE3NTM3MDcyMj', 'b093a1a3698f6206183bd5d7138d68dc8b9e2afdaa8c46807f6acd79fa89a564', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1F5VWlLWlk4VlF4dWNiIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9ReVVpdUxsbUNmYkZMVCIsIm5vbmNlIjoiYzVjYTcwMDViYzNkZjA2YTQyZGJmMWQ2MGY3MGE4MDkiLCJ0aW1lc3RhbXAiOjE3NTM3MDcyOTEsImV4cCI6MTc1Mz', 'd1a1c225141a073366cd00eb5fa5e3cfc2fbb432560e52442053c65642f81133', 'c5ca7005bc3df06a42dbf1d60f70a809', '2025-07-28 15:53:43', '2025-07-28 14:53:43', '2025-07-28 14:54:51'),
(61, 'order_R1cZnyqxlDa9QX', 56, NULL, 2000.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIwMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4OTFkZGFhOWJjYzkiLCJub25jZSI6ImE1Y2UxYWZiOGQyNDM4ZTI4MjBhNGJkZmYyMmE4MDdjIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzU0MzkzNTMwLCJpYXQiOjE3NTQzODk5Mz', 'e5c94ce109bd5aad51d3ab3c5c88c5558bde69df7b7d8647b56d907b5e88fcab', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1IxY1pueXF4bERhOVFYIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SMWNhUjJTOFZ5TkhZbCIsIm5vbmNlIjoiYTVjZTFhZmI4ZDI0MzhlMjgyMGE0YmRmZjIyYTgwN2MiLCJ0aW1lc3RhbXAiOjE3NTQzODk5OTAsImV4cCI6MTc1ND', '5b6fa203024f161bf3e48eb7d6920a70e390630a6737682e5b54b7a91235ed1c', 'a5ce1afb8d2438e2820a4bdff22a807c', '2025-08-05 13:32:12', '2025-08-05 12:32:12', '2025-08-05 12:33:10'),
(62, 'order_R3YQoNtW5HM4Ff', 53, NULL, 1300.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEzMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4OTg0ZTZjMWRlYzAiLCJub25jZSI6ImRjMjE1ZmQ5ZWY5NmM3YjQ4MjA4YjJlMGYyNDM4ZDU1IiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzU0ODE1NjEyLCJpYXQiOjE3NTQ4MTIwMT', 'ad7c20d9a9e8ec386893d406e55921e00e4ac6c51131952922689ad0ce9b1a0d', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1IzWVFvTnRXNUhNNEZmIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SM1lTMnJTME5vTGhjTiIsIm5vbmNlIjoiZGMyMTVmZDllZjk2YzdiNDgyMDhiMmUwZjI0MzhkNTUiLCJ0aW1lc3RhbXAiOjE3NTQ4MTIxMDAsImV4cCI6MTc1ND', '5f500977dc7335ceae4a65cfd9285b0234c4452b6fa8a1f78dda7add8c2e9e62', 'dc215fd9ef96c7b48208b2e0f2438d55', '2025-08-10 10:46:55', '2025-08-10 09:46:55', '2025-08-10 09:48:20'),
(63, 'order_R3zreXjDlDgRO7', 54, NULL, 18878.82, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjE4ODc4ODIsImN1cnJlbmN5IjoiSU5SIiwicmVjZWlwdCI6Im9yZGVyX3JjcHRpZF82ODk5YzdjZDc2OGRmIiwibm9uY2UiOiI0Mjc3MGIxYmI2NWRmM2JhOGE4MzJiMTdiNjU2OTdlZiIsInVzZXJfaWQiOiI1NCIsImV4cCI6MTc1NDkxMjIyMSwiaWF0IjoxNzU0OTA4Nj', '61f749c8636f13a03b4e660a5b4e38b25880e3e36c57c55ae3d276cf0e165d49', NULL, NULL, '42770b1bb65df3ba8a832b17b65697ef', '2025-08-11 13:37:03', '2025-08-11 12:37:03', NULL),
(64, 'order_RHxCjrMCet0cMx', 53, NULL, 1300.00, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjEzMDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4Yzg0N2FmZGEwYjIiLCJub25jZSI6IjdiNzY4OWExNjc4ZDhjNWY2ZmRjYWIwNmNkMTc3NzAwIiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzU3OTU5NjE1LCJpYXQiOjE3NTc5NTYwMT', 'e7a9c3df9ed06c7c0553deebc89f3536234872554177b938fc3cd202b36181ed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JIeENqck1DZXQwY014IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SSHhEdU5tZzJyYTJTWSIsIm5vbmNlIjoiN2I3Njg5YTE2NzhkOGM1ZjZmZGNhYjA2Y2QxNzc3MDAiLCJ0aW1lc3RhbXAiOjE3NTc5NTYwOTcsImV4cCI6MTc1Nz', '16e3374e8ed4de1d3cb3ecd26eba52051ecf2177a9e53400c62f65ec92f0871d', '7b7689a1678d8c5f6fdcab06cd177700', '2025-09-15 20:06:57', '2025-09-15 19:06:57', '2025-09-15 19:08:17'),
(65, 'order_RMkZnj50jF6Roi', 54, NULL, 2.50, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ZDg0MjkwNmZhNTEiLCJub25jZSI6ImMxM2E4NWU1YjdmOWU5MDE0ZmU2M2E0NGZkZTZlNmNlIiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzU5MDA2ODgwLCJpYXQiOjE3NTkwMDMyODB9.I', 'ad593d091ca47ec97c6b9c3223753333b1022d6f45e1e8bc97e0bf4eb19fb330', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNa1puajUwakY2Um9pIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STWthYUduUHNHWVJjQiIsIm5vbmNlIjoiYzEzYTg1ZTViN2Y5ZTkwMTRmZTYzYTQ0ZmRlNmU2Y2UiLCJ0aW1lc3RhbXAiOjE3NTkwMDMzNDEsImV4cCI6MTc1OT', '18049941c07825c8139e4b0182e5693d271af4096a5c65da9fd275bcbd0b6535', 'c13a85e5b7f9e9014fe63a44fde6e6ce', '2025-09-27 23:01:21', '2025-09-27 22:01:21', '2025-09-27 22:02:21'),
(66, 'order_RMkpvcIFvzimiW', 54, NULL, 2.50, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ZDg0NjI0ODdiYTUiLCJub25jZSI6IjdlYmUyZTBjNjk4NzUxMzU1NjNjZDkyMDRiZTY1MzY2IiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzU5MDA3Nzk2LCJpYXQiOjE3NTkwMDQxOTZ9.d', 'd8de0e8ae1959328aab2f1d3550e0ab9423e1923714189f6fbc845827b81b80e', NULL, NULL, '7ebe2e0c69875135563cd9204be65366', '2025-09-27 23:16:37', '2025-09-27 22:16:37', NULL),
(67, 'order_RMmNdMnx6F2EpN', 54, NULL, 5.90, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjU5MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ZDg1YjYwZDI4ZmIiLCJub25jZSI6ImY2OTA1ZmI1Y2M5N2I0ZGU3NzIxYWU2ZGJjYWViYzkxIiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzU5MDEzMjMyLCJpYXQiOjE3NTkwMDk2MzJ9.d', 'ec8e8c7bf99e9bb2da55ff0023af909629867a84486e6eb95376a1d7749aab03', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNbU5kTW54NkYyRXBOIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STW1Oc2xFdUdFSGNaRyIsIm5vbmNlIjoiZjY5MDVmYjVjYzk3YjRkZTc3MjFhZTZkYmNhZWJjOTEiLCJ0aW1lc3RhbXAiOjE3NTkwMDk2NjIsImV4cCI6MTc1OT', '031554e668f44bdc975573dd78fc140763c8d28dd52efe0c52bb74ccfa210f59', 'f6905fb5cc97b4de7721ae6dbcaebc91', '2025-09-28 00:47:13', '2025-09-27 23:47:13', '2025-09-27 23:47:42'),
(68, 'order_RMw2oCJ1TjeAZQ', 54, NULL, 5.90, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjU5MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ZDhlMDUxN2U0NzIiLCJub25jZSI6ImFkZmYwMTViOTQ4ZTJjZTVlN2U2MzIxMWNmNTIxZDdiIiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzU5MDQ3MjY1LCJpYXQiOjE3NTkwNDM2NjV9.D', 'f365b5f2205283b060379277c24da5907fc414be19bd9344064504406f29aaa5', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNdzJvQ0oxVGplQVpRIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STXczNVZqOXp5emdNeiIsIm5vbmNlIjoiYWRmZjAxNWI5NDhlMmNlNWU3ZTYzMjExY2Y1MjFkN2IiLCJ0aW1lc3RhbXAiOjE3NTkwNDM2OTksImV4cCI6MTc1OT', '227bfe70eefcca26106fe2bd21793cb1004ad7c9293e2a572aa4eab4600a1dbf', 'adff015b948e2ce5e7e63211cf521d7b', '2025-09-28 10:14:28', '2025-09-28 09:14:28', '2025-09-28 09:14:59'),
(69, 'order_RMwEVXcdAkGJkd', 54, NULL, 5.90, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjU5MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ZDhlMmVjODYwMWIiLCJub25jZSI6IjQ4MTdhOWU1MTFjMmI4YzU4OTcyMzk4ZjIxNzY5Y2VkIiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzU5MDQ3OTMyLCJpYXQiOjE3NTkwNDQzMzJ9.M', '4e07e774be23a031659afa64a39726259610d2659ec40b4df9ce9e0b7406d72a', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNd0VWWGNkQWtHSmtkIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STXdFb2FGV2ZMUGNIUSIsIm5vbmNlIjoiNDgxN2E5ZTUxMWMyYjhjNTg5NzIzOThmMjE3NjljZWQiLCJ0aW1lc3RhbXAiOjE3NTkwNDQzNjUsImV4cCI6MTc1OT', 'baaad745468fb61f6ed8c9c51f9a20b77e387a3f8e045bc948aed266fb245842', '4817a9e511c2b8c58972398f21769ced', '2025-09-28 10:25:32', '2025-09-28 09:25:32', '2025-09-28 09:26:05'),
(70, 'order_RMwiw8o8kMtzPZ', 54, NULL, 5.90, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjU5MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY4ZDhlOWFiNDE1ZGEiLCJub25jZSI6IjFhNGI5NjhmYTFhZTI4ZWRiNmUyNzFlN2UzNGM4ZmViIiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzU5MDQ5NjU5LCJpYXQiOjE3NTkwNDYwNTl9.2', '9eb33b5625972cb3c9e57b9c6ea9f0aacdb4c07f6f8916bd4236840058d355c9', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JNd2l3OG84a010elBaIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STXdqRENRaml6M1BSNyIsIm5vbmNlIjoiMWE0Yjk2OGZhMWFlMjhlZGI2ZTI3MWU3ZTM0YzhmZWIiLCJ0aW1lc3RhbXAiOjE3NTkwNDYwOTIsImV4cCI6MTc1OT', '9ac104e6a2823ad7902619a8e65d201f4c4d3f07e292cf57b14483aaad442db2', '1a4b968fa1ae28edb6e271e7e34c8feb', '2025-09-28 10:54:21', '2025-09-28 09:54:21', '2025-09-28 09:54:52'),
(71, 'order_RN7k6e3kjTTIrh', 54, NULL, 37.76, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjM3NzYsImN1cnJlbmN5IjoiSU5SIiwicmVjZWlwdCI6Im9yZGVyX3JjcHRpZF82OGQ5ODE0MWVjYmQ1Iiwibm9uY2UiOiI1ZmNiMDhiMjQxNDBlOWViMzNlNjI4NDNmYmEwMzlkOSIsInVzZXJfaWQiOiI1NCIsImV4cCI6MTc1OTA4ODQ2NSwiaWF0IjoxNzU5MDg0ODY1fQ', 'eca02458b052d0c51132cf4de252b354804ff39af73ffbab5ed0452c243be953', NULL, NULL, '5fcb08b24140e9eb33e62843fba039d9', '2025-09-28 21:41:08', '2025-09-28 20:41:08', NULL),
(72, 'order_RNOdsPMdDcB4pg', 54, NULL, 37.76, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjM3NzYsImN1cnJlbmN5IjoiSU5SIiwicmVjZWlwdCI6Im9yZGVyX3JjcHRpZF82OGRhNjliZGE5YzQ0Iiwibm9uY2UiOiJhYjMxMzAzYWFjODE4MWE5MmU2NzAzODViYjkwMjA1ZiIsInVzZXJfaWQiOiI1NCIsImV4cCI6MTc1OTE0Nzk4MSwiaWF0IjoxNzU5MTQ0MzgxfQ', '66bafbf947318be068c91365ff957f3713287250823d50eadbddee4bd44cf702', NULL, NULL, 'ab31303aac8181a92e670385bb90205f', '2025-09-29 14:13:04', '2025-09-29 13:13:04', NULL),
(73, 'order_RNOpvui464vaQw', 54, NULL, 37.76, NULL, 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjM3NzYsImN1cnJlbmN5IjoiSU5SIiwicmVjZWlwdCI6Im9yZGVyX3JjcHRpZF82OGRhNmM2YzVhMzI0Iiwibm9uY2UiOiJhZDdiYmZhMzI3M2M5ZDU0M2UwYjAyNDc1YzU3NzhiZCIsInVzZXJfaWQiOiI1NCIsImV4cCI6MTc1OTE0ODY2OCwiaWF0IjoxNzU5MTQ1MDY4fQ', 'b866c48e73d1df74f21168ce7beaadbed2f5f5c86d47311262ac5103adac5469', NULL, NULL, 'ad7bbfa3273c9d543e0b02475c5778bd', '2025-09-29 14:24:28', '2025-09-29 13:24:28', NULL),
(74, 'order_RNQ1deNS5OD0of', 54, NULL, 19.47, NULL, 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjE5NDcsImN1cnJlbmN5IjoiSU5SIiwicmVjZWlwdCI6Im9yZGVyX3JjcHRpZF82OGRhN2NjNjM1MTRmIiwibm9uY2UiOiJlYmJlMDgyMzhmZWE4OWM2OTQ5Y2E4YjFlYWY4NjU4MiIsInVzZXJfaWQiOiI1NCIsImV4cCI6MTc1OTE1Mjg1NCwiaWF0IjoxNzU5MTQ5MjU0fQ', '39113db28a793b60434d8a7cbc8212cd1b8386d81da06dde4e1d3c558d71336b', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JOUTFkZU5TNU9EMG9mIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9STlExd1p3RXhzNktWSiIsIm5vbmNlIjoiZWJiZTA4MjM4ZmVhODljNjk0OWNhOGIxZWFmODY1ODIiLCJ0aW1lc3RhbXAiOjE3NTkxNDkyODgsImV4cCI6MTc1OT', '5e42bb300e47b7568df0b3d7e81d9d50328299a12db298e01b4643402ec8643b', 'ebbe08238fea89c6949ca8b1eaf86582', '2025-09-29 15:34:15', '2025-09-29 14:34:15', '2025-09-29 14:34:48'),
(75, 'order_RcX394Hpmc7CdP', 54, 321, 2.78, '{\"base_amount\":2.36,\"tax_amount\":0.42,\"tax_rate\":18,\"total_amount\":2.78}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjI3OCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MGNkNjljYTJmOGEiLCJub25jZSI6IjFlZWJkNTk0Yjk3MDk3ZDNiMTE2ZDBmM2EzMzA0OGE0IiwidXNlcl9pZCI6IjU0IiwiZXhwIjoxNzYyNDUyNjUyLCJpYXQiOjE3NjI0NDkwNTJ9.l', '5ea20b2e9f2ae825def5648f801230c68198bc1c1c4fd363cb105a32a4a5a7d0', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JjWDM5NEhwbWM3Q2RQIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SY1g0bGtFOVVRWkt2MCIsIm5vbmNlIjoiMWVlYmQ1OTRiOTcwOTdkM2IxMTZkMGYzYTMzMDQ4YTQiLCJ0aW1lc3RhbXAiOjE3NjI0NDkxNjIsImV4cCI6MTc2Mj', 'd909a805ceff5e25dd9661161a6e4239c25c416f6f4123ebd379e4a012beebb4', '1eebd594b97097d3b116d0f3a33048a4', '2025-11-06 23:40:52', '2025-11-06 22:40:52', '2025-11-06 22:42:42'),
(76, 'order_RdERQY7GOVeCgo', 56, 198, 1180.00, '{\"base_amount\":1000,\"tax_amount\":180,\"tax_rate\":18,\"total_amount\":1180}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjExODAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MGYyYjg0OTQ3Y2YiLCJub25jZSI6IjIwOTYyZjExMDZiOTExMDc0NjQxYzgwZTIzZTVjZTlkIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzYyNjA1NDYwLCJpYXQiOjE3NjI2MDE4Nj', '3b3ec293f43ba49f87fe735e8fd23258bfc9aa8875937df2a471c004d4682bc4', NULL, NULL, '20962f1106b911074641c80e23e5ce9d', '2025-11-08 18:07:41', '2025-11-08 17:07:41', NULL),
(77, 'order_Rdx3ooTzgFJcq5', 56, 320, 2360.00, '{\"base_amount\":2000,\"tax_amount\":360,\"tax_rate\":18,\"total_amount\":2360}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjIzNjAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MTE5MTUwMDc4ODQiLCJub25jZSI6Ijk1MGJmNmIzYzVjYTdlNGQ4ZGIzOWQyYzdkYTllMjBmIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzYyNzYyNTkyLCJpYXQiOjE3NjI3NTg5OT', 'a2c2883c2f5957153fd7d36743bd0a6114ef2c2f3c1c61ec602b939afbe6058f', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JkeDNvb1R6Z0ZKY3E1IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZHg0MVZZZERiWjdqbSIsIm5vbmNlIjoiOTUwYmY2YjNjNWNhN2U0ZDhkYjM5ZDJjN2RhOWUyMGYiLCJ0aW1lc3RhbXAiOjE3NjI3NTkwMjEsImV4cCI6MTc2Mj', '8291cd116d5bdda4bf44a52f073988c3acdb8232fd7d02e21bc08cfc37f407ca', '950bf6b3c5ca7e4d8db39d2c7da9e20f', '2025-11-10 13:46:33', '2025-11-10 12:46:33', '2025-11-10 12:47:01'),
(78, 'order_Rdx4geu8g9Cfqd', 56, 198, 1180.00, '{\"base_amount\":1000,\"tax_amount\":180,\"tax_rate\":18,\"total_amount\":1180}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjExODAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MTE5MTgyNDkyZjYiLCJub25jZSI6Ijg5ZWQxNmQzZGI1MzE5NGRjMTE3YjUwOGYyMDkzZWNlIiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzYyNzYyNjQyLCJpYXQiOjE3NjI3NTkwND', '981865ff843f22998e386a879213481d231c560feb1f78e04bcdfbb2a3703278', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JkeDRnZXU4ZzlDZnFkIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZHg0c3lGbFNESGF5OCIsIm5vbmNlIjoiODllZDE2ZDNkYjUzMTk0ZGMxMTdiNTA4ZjIwOTNlY2UiLCJ0aW1lc3RhbXAiOjE3NjI3NTkwNjksImV4cCI6MTc2Mj', 'f6d3ed4a78ae3b859af32a62a789732cf6936cab6d90c3165acae0d8b0c8f9c6', '89ed16d3db53194dc117b508f2093ece', '2025-11-10 13:47:22', '2025-11-10 12:47:22', '2025-11-10 12:47:49'),
(79, 'order_Rgg5F7tSdGrcO7', 51, 181, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MWFhNjcxZWVjNWIiLCJub25jZSI6IjhkMDlhZTYyMDJlNGUzNWZmZTY2MWYwMDY0ZWI1YTllIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzMzU3ODI1LCJpYXQiOjE3NjMzNTQyMj', '81036b64312c5bcaa2c51822e9b61ff776154ee27e773b6ed6ff74774850cfd2', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JnZzVGN3RTZEdyY083IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZ2c1V050ZGMzdXRWVCIsIm5vbmNlIjoiOGQwOWFlNjIwMmU0ZTM1ZmZlNjYxZjAwNjRlYjVhOWUiLCJ0aW1lc3RhbXAiOjE3NjMzNTQyODQsImV4cCI6MTc2Mz', 'd0c4d70855eaec1f983c82bc91eb33d5b81a35604a78562091a3442e6d377d08', '8d09ae6202e4e35ffe661f0064eb5a9e', '2025-11-17 11:07:06', '2025-11-17 10:07:06', '2025-11-17 10:08:04'),
(80, 'order_RggIl6rakqZkzA', 51, 184, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MWFhOTcyNzNiMDMiLCJub25jZSI6IjNiOWE2MDhiMDdjOWRkNDQ5NWFhODA0OTgxYWNhOGExIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzMzU4NTk0LCJpYXQiOjE3NjMzNTQ5OT', '7860142e3dff52defa742e2106007dce7719093cc208a5b3e4bd0be8d6ac648e', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JnZ0lsNnJha3Faa3pBIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SZ2dKVmJxWFJHT3YwdyIsIm5vbmNlIjoiM2I5YTYwOGIwN2M5ZGQ0NDk1YWE4MDQ5ODFhY2E4YTEiLCJ0aW1lc3RhbXAiOjE3NjMzNTUwNjgsImV4cCI6MTc2Mz', '56274409fc82c0c448a8b770a023697cb8c76e404cd1b90e039056d0343c5790', '3b9a608b07c9dd4495aa804981aca8a1', '2025-11-17 11:19:54', '2025-11-17 10:19:54', '2025-11-17 10:21:08'),
(81, 'order_RiImEOKnN8Lp5M', 51, 182, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjAwZjljYWU2ZDQiLCJub25jZSI6IjIyMDliYjQwYjgyNWJiNTQxODc1NDJhNmE4OTg2ODA1IiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzNzEyNDI4LCJpYXQiOjE3NjM3MDg4Mj', '93112cd692b1f51fadff9bf045009cb59b591f72dc140327768f14086021c117', NULL, NULL, '2209bb40b825bb54187542a6a8986805', '2025-11-21 13:37:10', '2025-11-21 12:37:10', NULL),
(82, 'order_RiInqB94hkKyqw', 51, 182, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjAwZmY5MzEzMjMiLCJub25jZSI6IjJhZGI2YjFlZWE5NWM4ZTYyNDJkZDFmYTMyMmFlMGJiIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzNzEyNTIxLCJpYXQiOjE3NjM3MDg5Mj', 'dad8463266ebd125edc344be204e4ea91fc9d6e258d5306138b0f4edde6f0eb1', NULL, NULL, '2adb6b1eea95c8e6242dd1fa322ae0bb', '2025-11-21 13:38:41', '2025-11-21 12:38:41', NULL),
(83, 'order_RiIqNR7LvCLZ8O', 51, 182, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjAxMDg5NzI1ZDEiLCJub25jZSI6ImVhNDY4MTVlNGQ2YmY2NDc0YTlmM2U2ZTNhYTcxNDMzIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzNzEyNjY1LCJpYXQiOjE3NjM3MDkwNj', '199044a12d1c149e54a02ba2407a690e47aef1f4e49602ade5b9dcefc6fc3c38', NULL, NULL, 'ea46815e4d6bf6474a9f3e6e3aa71433', '2025-11-21 13:41:05', '2025-11-21 12:41:05', NULL),
(84, 'order_RiIsajfT58V8rd', 51, 182, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjAxMTA3MWMxMjAiLCJub25jZSI6ImE5ZjAwMjgxZmMyZTRkNTdkMWY4Y2RhNWYwYjdmMGVkIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzNzEyNzkxLCJpYXQiOjE3NjM3MDkxOT', 'eadffd71dbb924b9602b7adb18eca24cad74dae8a6ded70de25e560cb521f759', NULL, NULL, 'a9f00281fc2e4d57d1f8cda5f0b7f0ed', '2025-11-21 13:43:11', '2025-11-21 12:43:11', NULL),
(85, 'order_RiK289Luh9KLbg', 51, 182, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjAyMGU1YjJiOGIiLCJub25jZSI6ImM0MWZkNDQzMmIyNWY5Nzk4YWNkZWZjNTk2OTk5Nzg3IiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzNzE2ODUzLCJpYXQiOjE3NjM3MTMyNT', 'fc65b5efcbe7c4b0c37cb35f7d0ec1ef1d0143de84dc2f1dccc951d8e0c1455e', NULL, NULL, 'c41fd4432b25f9798acdefc596999787', '2025-11-21 14:50:54', '2025-11-21 13:50:54', NULL),
(86, 'order_RiKLcRuHZm6JnA', 51, 182, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjAyNTM5OTZjZWMiLCJub25jZSI6ImQwOTQ5NGUwMGY3MDI2YmIzOTZmZjNiMmNjZTljZDVlIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzYzNzE3OTYxLCJpYXQiOjE3NjM3MTQzNj', '0ab4891da7f2a8215e4a32be8b5dec9ce07e10d217177b30a7c581eab79f246c', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JpS0xjUnVIWm02Sm5BIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SaUtMdjZrQ1dDY2hJdCIsIm5vbmNlIjoiZDA5NDk0ZTAwZjcwMjZiYjM5NmZmM2IyY2NlOWNkNWUiLCJ0aW1lc3RhbXAiOjE3NjM3MTQ0MTIsImV4cCI6MTc2Mz', '0be12cd145bfb022b138bab95199208acc8e2323ae64f54b176fb044660f06a3', 'd09494e00f7026bb396ff3b2cce9cd5e', '2025-11-21 15:09:21', '2025-11-21 14:09:21', '2025-11-21 14:10:12'),
(87, 'order_RkKMzY6xtOhezV', 51, 185, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjZjZjRlYzU1MzMiLCJub25jZSI6ImQzYmM3OTFjNzY2OTRlZGM5MGZiNDhhZTQyNzk4ZmQ2IiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MTU0NzE4LCJpYXQiOjE3NjQxNTExMT', '010128db88c623cd31284fba87f59f356e3bf89548f348787a938c51bcff8017', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS016WTZ4dE9oZXpWIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tON2FjYVlFNmw0OSIsIm5vbmNlIjoiZDNiYzc5MWM3NjY5NGVkYzkwZmI0OGFlNDI3OThmZDYiLCJ0aW1lc3RhbXAiOjE3NjQxNTExNTcsImV4cCI6MTc2ND', 'c6705d7924ab3efa47e875519aad9990de5e89cadb4397effd873cdd5817c441', 'd3bc791c76694edc90fb48ae42798fd6', '2025-11-26 16:28:39', '2025-11-26 15:28:39', '2025-11-26 15:29:17'),
(88, 'order_RkKO3XSEaQkrXy', 51, 186, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjZjZjhiYzUwYWYiLCJub25jZSI6ImRhNGQ0MTFlNTVmOTVlNDIwNzIxOTFkNGU2M2EwOTYxIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MTU0Nzc5LCJpYXQiOjE3NjQxNTExNz', '80849767f4d42e230d0bca3458880bb4ceb3c8c34141d16c2ff093f1a5b18ac1', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS08zWFNFYVFrclh5IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tPN1BWVkRKVmFjTyIsIm5vbmNlIjoiZGE0ZDQxMWU1NWY5NWU0MjA3MjE5MWQ0ZTYzYTA5NjEiLCJ0aW1lc3RhbXAiOjE3NjQxNTEyMTAsImV4cCI6MTc2ND', 'fbbb612bc7d4eb3e7f8c617f591569dc534d929b7385da8c47c92156eae55179', 'da4d411e55f95e42072191d4e63a0961', '2025-11-26 16:29:40', '2025-11-26 15:29:40', '2025-11-26 15:30:10'),
(89, 'order_RkKP3wQVnsxtmD', 51, 187, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjZjZmM1NmYxNGMiLCJub25jZSI6ImQ4ODM1MzJjZDA1MGVhZWIzMTE5ZjFmMGY4ZGQ1MDBiIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MTU0ODM3LCJpYXQiOjE3NjQxNTEyMz', 'affccd3baa4660269ab25631938079d165e8e07ae0378a2ff045eea8de610a62', NULL, NULL, 'd883532cd050eaeb3119f1f0f8dd500b', '2025-11-26 16:30:37', '2025-11-26 15:30:37', NULL),
(90, 'order_RkKPVo4z4Og0FB', 51, 187, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjZjZmRlZWQ5ODMiLCJub25jZSI6IjcwZjA0NmE2NjdhNGRlNmQzNzY1NWEzYzZiOWU1YjdkIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MTU0ODYyLCJpYXQiOjE3NjQxNTEyNj', '0e206db2651a3e524093fc2799a2519c3b98f0946bfb59bfe8addb1ceeede9de', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS1BWbzR6NE9nMEZCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tQWmNnNlp0ZjJ1RCIsIm5vbmNlIjoiNzBmMDQ2YTY2N2E0ZGU2ZDM3NjU1YTNjNmI5ZTViN2QiLCJ0aW1lc3RhbXAiOjE3NjQxNTEyOTcsImV4cCI6MTc2ND', '7f0575ebae486e3f1ffa5203b3f5f93330b27c92064035894c70db6a3c6b71c3', '70f046a667a4de6d37655a3c6b9e5b7d', '2025-11-26 16:31:03', '2025-11-26 15:31:03', '2025-11-26 15:31:37'),
(91, 'order_RkKTZjgg3eiDs0', 51, 188, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjZkMGM1YmNmZjgiLCJub25jZSI6ImNjZTJkZmM5NTFkNGE1MjU0MzliYzU0YTRiNGM4ODNhIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MTU1MDkzLCJpYXQiOjE3NjQxNTE0OT', '4d46db1550a8bec706af60e7b784821cc98e6fcfbd768d89f6f7bbd5ec34e34c', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS1RaamdnM2VpRHMwIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tUbTdmaVZFYkQ1MSIsIm5vbmNlIjoiY2NlMmRmYzk1MWQ0YTUyNTQzOWJjNTRhNGI0Yzg4M2EiLCJ0aW1lc3RhbXAiOjE3NjQxNTE1NDEsImV4cCI6MTc2ND', '41026c0a803a6aa040c1107dda9da1ae7b95995af46517d110ad3e87545ad5c5', 'cce2dfc951d4a525439bc54a4b4c883a', '2025-11-26 16:34:53', '2025-11-26 15:34:53', '2025-11-26 15:35:41'),
(92, 'order_RkKUf2IfdZBQ5r', 51, 189, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjZkMTAzNjVjNDMiLCJub25jZSI6IjdhNmMzNzYzNTM2NzVkNjM2MDE5MDA0NGU4NGFhM2YwIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MTU1MTU1LCJpYXQiOjE3NjQxNTE1NT', '5b8032653a66f9a4ae7efaa2e1e07036a9674b4a94e43714f5c405a2c2d3e546', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrS1VmMklmZFpCUTVyIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa0tVajZycnFaSk5XdSIsIm5vbmNlIjoiN2E2YzM3NjM1MzY3NWQ2MzYwMTkwMDQ0ZTg0YWEzZjAiLCJ0aW1lc3RhbXAiOjE3NjQxNTE1ODYsImV4cCI6MTc2ND', '98c485246218b2ea76bd616151b427a1c7d5d539fa1ce48a3ec9df18d71be93a', '7a6c376353675d6360190044e84aa3f0', '2025-11-26 16:35:55', '2025-11-26 15:35:55', '2025-11-26 15:36:26'),
(93, 'order_RkpyQpzYUQemUm', 53, 327, 3540.00, '{\"base_amount\":3000,\"tax_amount\":540,\"tax_rate\":18,\"total_amount\":3540}', 'created', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjM1NDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5Mjg4MjBmYTNmMDUiLCJub25jZSI6IjYxYmZiY2YyYzhiYzgxN2Q0M2VhYzgwM2QyNjUzMmZhIiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzY0MjY2MDE1LCJpYXQiOjE3NjQyNjI0MT', '1410a5035dd517f468b23013d53b3febb03fddfeeda1a75613cee15a8f7af3b5', NULL, NULL, '61bfbcf2c8bc817d43eac803d26532fa', '2025-11-27 23:23:36', '2025-11-27 22:23:36', NULL),
(94, 'order_Rkpzz11hikhFZB', 53, 327, 3540.00, '{\"base_amount\":3000,\"tax_amount\":540,\"tax_rate\":18,\"total_amount\":3540}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjM1NDAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5Mjg4MjY4OGQzNTgiLCJub25jZSI6ImJlYmVkZTdkYTYxMzYyNTM0NDk3NTdlNTg2YTkxM2U5IiwidXNlcl9pZCI6IjUzIiwiZXhwIjoxNzY0MjY2MTA0LCJpYXQiOjE3NjQyNjI1MD', '9e4890043a21cc12bfeea72765501df4891292ef7eeac584a5912fcac459e1c4', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JrcHp6MTFoaWtoRlpCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9Sa3EwTjVBUEZid1J3SiIsIm5vbmNlIjoiYmViZWRlN2RhNjEzNjI1MzQ0OTc1N2U1ODZhOTEzZTkiLCJ0aW1lc3RhbXAiOjE3NjQyNjI1NDEsImV4cCI6MTc2ND', '281c429bfee7745659d8cbcc98d082596446f246409236b7036acf17ee3da4af', 'bebede7da6136253449757e586a913e9', '2025-11-27 23:25:04', '2025-11-27 22:25:04', '2025-11-27 22:25:41'),
(95, 'order_Rl3fH7ofq1Omm7', 51, 190, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MjkzZTY2MTkxNGUiLCJub25jZSI6IjkyYTcxNjI4NWFhNDdhM2ViZDliY2ZhOTk0NGFmNmJiIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzY0MzE0MjMwLCJpYXQiOjE3NjQzMTA2Mz', 'e3de60f083603c0dac7e4ae60620a8efa6308d600ed92fc7ff898d38481ff5aa', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1JsM2ZIN29mcTFPbW03IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SbDNmT2RZMmVXaWpiUyIsIm5vbmNlIjoiOTJhNzE2Mjg1YWE0N2EzZWJkOWJjZmE5OTQ0YWY2YmIiLCJ0aW1lc3RhbXAiOjE3NjQzMTA2ODIsImV4cCI6MTc2ND', '86561ba9e0803bf2d8269af9e6807c5893a68bbdcc30440d12b7ffe71d18ec16', '92a716285aa47a3ebd9bcfa9944af6bb', '2025-11-28 12:47:11', '2025-11-28 11:47:11', '2025-11-28 11:48:02'),
(96, 'order_RlsJfiIhNkZICB', 56, 178, 1180.00, '{\"base_amount\":1000,\"tax_amount\":180,\"tax_rate\":18,\"total_amount\":1180}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjExODAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5MmJmNzJkNmNjZjYiLCJub25jZSI6ImNlZjUyNDgwYzc2ZDc0MTEyNTM5ZmFjZGUyMGQ4OGI5IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzY0NDkyNjA1LCJpYXQiOjE3NjQ0ODkwMD', 'd34f5e6aeda713678399c3405d61bfe1c3a315e42f6e72d16ad98421e0727593', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1Jsc0pmaUloTmtaSUNCIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9SbHNKd2E0OE42Y0xCTyIsIm5vbmNlIjoiY2VmNTI0ODBjNzZkNzQxMTI1MzlmYWNkZTIwZDg4YjkiLCJ0aW1lc3RhbXAiOjE3NjQ0ODkwMzYsImV4cCI6MTc2ND', '9b02c8b631111cc6f6b57e8c06ae105f05d3fb536621a73b97efa4eb108353de', 'cef52480c76d74112539facde20d88b9', '2025-11-30 14:20:06', '2025-11-30 13:20:06', '2025-11-30 13:20:36'),
(97, 'order_SOOdLQR3fwspnp', 51, 193, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5YWM0ZDliNDNiMjQiLCJub25jZSI6IjIwODNjNzEwZDkzOGNjMTNmMzZjOTQxNzA3ZWUwOGExIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzcyOTAzMzM5LCJpYXQiOjE3NzI4OTk3Mz', 'e7ade88feee68f636bca4cb8b501582ee6c1c2cebef7a4fe154758377ed6e715', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1NPT2RMUVIzZndzcG5wIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9TT09kYXhKUlpUSkY0NyIsIm5vbmNlIjoiMjA4M2M3MTBkOTM4Y2MxM2YzNmM5NDE3MDdlZTA4YTEiLCJ0aW1lc3RhbXAiOjE3NzI4OTk4NTgsImV4cCI6MTc3Mj', 'd08884dbb06396ba63910ce92fe14e37fc852892ef0fdd0c81248519b4e5de7b', '2083c710d938cc13f36c941707ee08a1', '2026-03-07 22:38:59', '2026-03-07 21:38:59', '2026-03-07 21:40:58'),
(98, 'order_SOOg1M8sZ7P0az', 51, 194, 5162.50, '{\"base_amount\":4375,\"tax_amount\":787.5,\"tax_rate\":18,\"total_amount\":5162.5}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjUxNjI1MCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5YWM0ZTMyZDQ2ZjciLCJub25jZSI6ImM5YmJiZWMwMGViN2E0ZmRlYjRjNmMwM2JkMDBhNzFlIiwidXNlcl9pZCI6IjUxIiwiZXhwIjoxNzcyOTAzNDkwLCJpYXQiOjE3NzI4OTk4OT', '8c972be8b606b6347469f0abc7ceea92231c3b2dc73de9f7fda01af4a69be2d0', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1NPT2cxTThzWjdQMGF6IiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9TT09nTHQ2Nmc4a3VjdiIsIm5vbmNlIjoiYzliYmJlYzAwZWI3YTRmZGViNGM2YzAzYmQwMGE3MWUiLCJ0aW1lc3RhbXAiOjE3NzI4OTk5MzksImV4cCI6MTc3Mj', 'fc454e5852f93942a9bb1fcf2b9cea6a09539509f0ae419c6520fc0527e5ee90', 'c9bbbec00eb7a4fdeb4c6c03bd00a71e', '2026-03-07 22:41:31', '2026-03-07 21:41:31', '2026-03-07 21:42:19'),
(99, 'order_SPTon0SnLjjvao', 56, 340, 1770.00, '{\"base_amount\":1500,\"tax_amount\":270,\"tax_rate\":18,\"total_amount\":1770}', 'completed', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhbW91bnQiOjE3NzAwMCwiY3VycmVuY3kiOiJJTlIiLCJyZWNlaXB0Ijoib3JkZXJfcmNwdGlkXzY5YWZlOWQxNzI3ZjciLCJub25jZSI6ImI4MjE0NTM3MjdlZDc5MDRmYzZmM2U3ZTUyZTIyOGQ0IiwidXNlcl9pZCI6IjU2IiwiZXhwIjoxNzczMTM5OTM3LCJpYXQiOjE3NzMxMzYzMz', '6f40eba80bac30895086a6994db252f232cb855ca277f92942942d5bd356c518', 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJyYXpvcnBheV9vcmRlcl9pZCI6Im9yZGVyX1NQVG9uMFNuTGpqdmFvIiwicmF6b3JwYXlfcGF5bWVudF9pZCI6InBheV9TUFRwV1Y1RUR3djVmaCIsIm5vbmNlIjoiYjgyMTQ1MzcyN2VkNzkwNGZjNmYzZTdlNTJlMjI4ZDQiLCJ0aW1lc3RhbXAiOjE3NzMxMzYzOTYsImV4cCI6MTc3Mz', '3b7cb282b36c1d6ff8808c96b3a906041b4c8257e5dd98d8eb873e7055ddb064', 'b821453727ed7904fc6f3e7e52e228d4', '2026-03-10 16:22:17', '2026-03-10 15:22:17', '2026-03-10 15:23:16');

-- --------------------------------------------------------

--
-- Table structure for table `settings`
--

CREATE TABLE `settings` (
  `key` varchar(50) NOT NULL,
  `value` text DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `settings`
--

INSERT INTO `settings` (`key`, `value`) VALUES
('cashfree_settings', '{\"live_app_id\":\"10326786f512bfe2e022405f8068762301\",\"live_secret_key\":\"cfsk_ma_prod_22c5a684fa3414bbb9642087c672430b_6bdb8ead\",\"test_app_id\":\"\",\"test_secret_key\":\"\",\"webhook_secret\":\"\",\"is_active\":true}'),
('cron_security_token', '8c6c7cf9698390d2f9e9b0189ff3434d'),
('footer_code', ''),
('google_oauth_settings', '{\"client_id\":\"120680254739-5gfa13jfe1omppubi6oe9n5tv6r3fgni.apps.googleusercontent.com\",\"client_secret\":\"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\",\"is_active\":true}'),
('head_code', '<meta name=\"description\" content=\"Arknox is your top choice for affordable, high-quality website and app development. Specializing in React, WordPress, PHP Laravel, Node.js, and game development\">\n\n<!-- Google tag (gtag.js) -->\n<script async src=\"https://www.googletagmanager.com/gtag/js?id=G-3Z19CW3B6N\"></script>\n<script>\n  window.dataLayer = window.dataLayer || [];\n  function gtag(){dataLayer.push(arguments);}\n  gtag(\'js\', new Date());\n\n  gtag(\'config\', \'G-3Z19CW3B6N\');\n</script>\n<script type=\"text/javascript\">\n    (function(c,l,a,r,i,t,y){\n        c[a]=c[a]||function(){(c[a].q=c[a].q||[]).push(arguments)};\n        t=l.createElement(r);t.async=1;t.src=\"https://www.clarity.ms/tag/\"+i;\n        y=l.getElementsByTagName(r)[0];y.parentNode.insertBefore(t,y);\n    })(window, document, \"clarity\", \"script\", \"pgsnj0modm\");\n</script>'),
('json_code', '<script type=\"application/ld+json\">\n{\n  \"@context\": \"https://schema.org\",\n  \"@graph\": [\n    {\n      \"@type\": \"Organization\",\n      \"@id\": \"https://arknox.com/#organization\",\n      \"name\": \"Arknox\",\n      \"url\": \"https://arknox.com\",\n      \"logo\": {\n        \"@type\": \"ImageObject\",\n        \"url\": \"https://arknox.com/assets/images/log.svg\",\n        \"width\": 200,\n        \"height\": 60\n      },\n      \"description\": \"Arknox is a professional web and mobile app development company delivering secure, high-performance, and scalable digital solutions. We specialize in custom software, fintech systems, UI/UX design, API development, and enterprise-grade applications with banking-level security.\",\n      \"foundingDate\": \"2020\",\n      \"areaServed\": \"Worldwide\",\n      \"slogan\": \"Secure. Scalable. High-Performance Digital Solutions.\",\n      \"contactPoint\": {\n        \"@type\": \"ContactPoint\",\n        \"contactType\": \"customer support\",\n        \"availableLanguage\": [\"English\"]\n      },\n      \"sameAs\": [\n        \"https://www.linkedin.com/company/arknox\",\n        \"https://twitter.com/arknox\",\n        \"https://www.facebook.com/arknox\"\n      ]\n    },\n\n    {\n      \"@type\": \"LocalBusiness\",\n      \"@id\": \"https://arknox.com/#localbusiness\",\n      \"name\": \"Arknox\",\n      \"url\": \"https://arknox.com\",\n      \"image\": [\n        \"https://arknox.com/uploads/68388dc308cb2_slider.jpeg\",\n        \"https://arknox.com/uploads/6838af2025456_slider2.jpeg\",\n        \"https://arknox.com/uploads/fintech.jpeg\",\n        \"https://arknox.com/uploads/ui_ux.jpeg\"\n      ],\n      \"description\": \"Arknox is a professional web and mobile app development company delivering secure, high-performance, and scalable digital solutions.\",\n      \"priceRange\": \"$$\",\n      \"aggregateRating\": {\n        \"@type\": \"AggregateRating\",\n        \"ratingValue\": \"4.9\",\n        \"reviewCount\": \"47\",\n        \"bestRating\": \"5\",\n        \"worstRating\": \"1\"\n      },\n      \"review\": [\n        {\n          \"@type\": \"Review\",\n          \"reviewRating\": {\n            \"@type\": \"Rating\",\n            \"ratingValue\": \"5\",\n            \"bestRating\": \"5\"\n          },\n          \"author\": {\n            \"@type\": \"Person\",\n            \"name\": \"James Thornton\"\n          },\n          \"reviewBody\": \"Arknox built our fintech platform with top-tier security. The team delivered on time and the code quality was exceptional. Highly recommended for any enterprise project.\"\n        },\n        {\n          \"@type\": \"Review\",\n          \"reviewRating\": {\n            \"@type\": \"Rating\",\n            \"ratingValue\": \"5\",\n            \"bestRating\": \"5\"\n          },\n          \"author\": {\n            \"@type\": \"Person\",\n            \"name\": \"Priya Mehta\"\n          },\n          \"reviewBody\": \"Outstanding UI/UX design work. Arknox transformed our app completely. User engagement increased by 60% after the redesign.\"\n        },\n        {\n          \"@type\": \"Review\",\n          \"reviewRating\": {\n            \"@type\": \"Rating\",\n            \"ratingValue\": \"5\",\n            \"bestRating\": \"5\"\n          },\n          \"author\": {\n            \"@type\": \"Person\",\n            \"name\": \"Mohammed Al-Rashid\"\n          },\n          \"reviewBody\": \"Professional, fast, and secure. Arknox developed our mobile app with banking-level security. Best development team we have worked with.\"\n        }\n      ]\n    },\n\n    {\n      \"@type\": \"WebSite\",\n      \"@id\": \"https://arknox.com/#website\",\n      \"url\": \"https://arknox.com\",\n      \"name\": \"Arknox\",\n      \"description\": \"Secure web and mobile app development company\",\n      \"publisher\": {\n        \"@id\": \"https://arknox.com/#organization\"\n      },\n      \"potentialAction\": {\n        \"@type\": \"SearchAction\",\n        \"target\": {\n          \"@type\": \"EntryPoint\",\n          \"urlTemplate\": \"https://arknox.com/search?q={search_term_string}\"\n        },\n        \"query-input\": \"required name=search_term_string\"\n      }\n    },\n\n    {\n      \"@type\": \"ProfessionalService\",\n      \"@id\": \"https://arknox.com/#services\",\n      \"name\": \"Arknox Development Services\",\n      \"provider\": {\n        \"@id\": \"https://arknox.com/#organization\"\n      },\n      \"hasOfferCatalog\": {\n        \"@type\": \"OfferCatalog\",\n        \"name\": \"Arknox Services\",\n        \"itemListElement\": [\n          {\n            \"@type\": \"Offer\",\n            \"itemOffered\": {\n              \"@type\": \"Service\",\n              \"name\": \"Custom Web Development\",\n              \"description\": \"Professional web development services for secure and scalable business websites using modern frameworks and best practices.\"\n            }\n          },\n          {\n            \"@type\": \"Offer\",\n            \"itemOffered\": {\n              \"@type\": \"Service\",\n              \"name\": \"Android & Mobile App Development\",\n              \"description\": \"Android and mobile app development solutions with modern UI design, high performance, and cross-platform compatibility.\"\n            }\n          },\n          {\n            \"@type\": \"Offer\",\n            \"itemOffered\": {\n              \"@type\": \"Service\",\n              \"name\": \"Fintech & Banking Software Development\",\n              \"description\": \"Banking-level security software and fintech application development including payment systems, wallets, and secure transaction processing.\"\n            }\n          },\n          {\n            \"@type\": \"Offer\",\n            \"itemOffered\": {\n              \"@type\": \"Service\",\n              \"name\": \"UI/UX Design\",\n              \"description\": \"Modern UI/UX design services for web and mobile applications delivering intuitive user experiences and conversion-optimized interfaces.\"\n            }\n          },\n          {\n            \"@type\": \"Offer\",\n            \"itemOffered\": {\n              \"@type\": \"Service\",\n              \"name\": \"API Development & Integration\",\n              \"description\": \"Custom REST and GraphQL API development, third-party integrations, and enterprise-grade backend systems.\"\n            }\n          },\n          {\n            \"@type\": \"Offer\",\n            \"itemOffered\": {\n              \"@type\": \"Service\",\n              \"name\": \"Enterprise Software Development\",\n              \"description\": \"Scalable enterprise-grade applications with robust architecture, security compliance, and long-term maintainability.\"\n            }\n          }\n        ]\n      }\n    },\n\n    {\n      \"@type\": \"FAQPage\",\n      \"@id\": \"https://arknox.com/#faq\",\n      \"mainEntity\": [\n        {\n          \"@type\": \"Question\",\n          \"name\": \"What services does Arknox offer?\",\n          \"acceptedAnswer\": {\n            \"@type\": \"Answer\",\n            \"text\": \"Arknox offers custom web development, Android and mobile app development, fintech and banking software, UI/UX design, API development, and enterprise-grade application solutions.\"\n          }\n        },\n        {\n          \"@type\": \"Question\",\n          \"name\": \"Does Arknox build secure fintech applications?\",\n          \"acceptedAnswer\": {\n            \"@type\": \"Answer\",\n            \"text\": \"Yes. Arknox specializes in banking-level security software and fintech application development, including payment gateways, digital wallets, and secure financial platforms.\"\n          }\n        },\n        {\n          \"@type\": \"Question\",\n          \"name\": \"Can Arknox develop mobile apps for Android?\",\n          \"acceptedAnswer\": {\n            \"@type\": \"Answer\",\n            \"text\": \"Yes. Arknox builds high-performance Android and cross-platform mobile applications with modern UI design, optimized for speed, security, and user experience.\"\n          }\n        },\n        {\n          \"@type\": \"Question\",\n          \"name\": \"Does Arknox provide UI/UX design services?\",\n          \"acceptedAnswer\": {\n            \"@type\": \"Answer\",\n            \"text\": \"Absolutely. Arknox provides complete UI/UX design services for both web and mobile platforms, focusing on intuitive design, brand consistency, and conversion optimization.\"\n          }\n        }\n      ]\n    }\n  ]\n}\n</script>'),
('maintenance_settings', '{\"is_active\":false,\"title\":\"Site Under Maintenance\",\"message\":\"Our website is currently undergoing maintenance. Please check back later.\"}'),
('payment_reminder_settings', '{\"frequency_days\":3,\"last_sent\":\"2026-03-31 05:30:15\",\"is_active\":true}'),
('razorpay_settings', '{\"live_key_id\":\"rzp_live_RMkneiYRI6pi8t\",\"live_key_secret\":\"z7kAMtxCCcw3QXPGMoka3K2A\",\"test_key_id\":\"rzp_test_RMkpCnhxQQCZt3\",\"test_key_secret\":\"5bxbBYUnSJROk0P8M9B0FQdY\",\"is_active\":true}'),
('setting_name', '0'),
('smtp_settings', '{\"protocol\":\"smtp\",\"smtp_host\":\"smtp.hostinger.com\",\"smtp_port\":\"465\",\"smtp_user\":\"notifications-noreply@arknox.in\",\"smtp_pass\":\"W&4oBAYaTi[g\",\"mailtype\":\"html\",\"smtp_crypto\":\"ssl\",\"charset\":\"utf-8\",\"newline\":\"\\r\\n\",\"wordwrap\":true}'),
('social_media_settings', '{\"links\":[{\"platform\":\"Youtube\",\"url\":\"https:\\/\\/www.youtube.com\\/@arknoxindia\",\"icon\":\"fab fa-youtube\",\"is_active\":true,\"id\":\"68447d54c68dd\",\"created_at\":\"2025-06-07 19:56:36\"},{\"platform\":\"Instagram\",\"url\":\"https:\\/\\/www.instagram.com\\/arknoxindia\\/\",\"icon\":\"fab fa-instagram\",\"is_active\":true,\"id\":\"68447d671df77\",\"created_at\":\"2025-06-07 19:56:55\"},{\"platform\":\"Facebook\",\"url\":\"https:\\/\\/www.facebook.com\\/profile.php?id=61574793631391\",\"icon\":\"fab fa-facebook\",\"is_active\":true,\"id\":\"68447efb9c5c6\",\"created_at\":\"2025-06-07 20:03:39\"},{\"platform\":\"WhatsApp\",\"url\":\"https:\\/\\/whatsapp.com\\/channel\\/0029VawlqiRHAdNSfcYUy13s\",\"icon\":\"fab fa-whatsapp\",\"is_active\":true,\"id\":\"68447f2fa7660\",\"created_at\":\"2025-06-07 20:04:31\"},{\"platform\":\"Telegram\",\"url\":\"https:\\/\\/t.me\\/arknoxindia\",\"icon\":\"fab fa-telegram\",\"is_active\":true,\"id\":\"68447fdd3317d\",\"created_at\":\"2025-06-07 20:07:25\"},{\"platform\":\"Linkedin\",\"url\":\"https:\\/\\/www.linkedin.com\\/in\\/arknox-technology-426752358\\/\",\"icon\":\"fab fa-linkedin\",\"is_active\":true,\"id\":\"6844803bb5458\",\"created_at\":\"2025-06-07 20:08:59\"}]}'),
('turnstile_settings', '{\"testing_mode\":false,\"production_site_key\":\"0x4AAAAAABgWmuTJXvq5jnKC\",\"production_secret_key\":\"0x4AAAAAABgWmueCNVI-0U-AjyZrhmMznSo\",\"test_site_key\":\"1x00000000000000000000AA\",\"test_secret_key\":\"1x0000000000000000000000000000000AA\",\"theme\":\"light\",\"size\":\"normal\",\"retry\":\"auto\",\"retry_interval\":8000,\"refresh_expired\":\"auto\",\"timeout\":30,\"required\":true,\"verify_url\":\"https:\\/\\/challenges.cloudflare.com\\/turnstile\\/v0\\/siteverify\"}');

-- --------------------------------------------------------

--
-- Table structure for table `source_code_products`
--

CREATE TABLE `source_code_products` (
  `id` int(10) UNSIGNED NOT NULL,
  `title` varchar(255) NOT NULL,
  `slug` varchar(255) NOT NULL,
  `description` text NOT NULL,
  `short_description` text DEFAULT NULL,
  `category_id` int(10) UNSIGNED NOT NULL,
  `price` decimal(10,2) NOT NULL,
  `discount_price` decimal(10,2) DEFAULT NULL,
  `featured_image` varchar(255) DEFAULT NULL,
  `gallery_images` text DEFAULT NULL,
  `demo_url` varchar(500) DEFAULT NULL,
  `technologies` text DEFAULT NULL,
  `features` text DEFAULT NULL,
  `requirements` text DEFAULT NULL,
  `file_size` varchar(50) DEFAULT NULL,
  `version` varchar(20) DEFAULT '1.0',
  `downloads_count` int(11) DEFAULT 0,
  `status` enum('active','inactive','draft') DEFAULT 'draft',
  `featured` tinyint(1) DEFAULT 0,
  `created_at` datetime NOT NULL,
  `updated_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Dumping data for table `source_code_products`
--

INSERT INTO `source_code_products` (`id`, `title`, `slug`, `description`, `short_description`, `category_id`, `price`, `discount_price`, `featured_image`, `gallery_images`, `demo_url`, `technologies`, `features`, `requirements`, `file_size`, `version`, `downloads_count`, `status`, `featured`, `created_at`, `updated_at`) VALUES
(16, 'Chicken Road Game Source Code', 'chicken-road-game-source-code', '<h1><strong>Chicken Road &ndash; Next-Gen Crash Game with Manual Control &amp; Advanced Admin Panel</strong></h1>\r\n\r\n<h3><strong>Welcome to the Future of Crash Gaming</strong></h3>\r\n\r\n<p><strong>Developed by InOut Games</strong>, <em>Chicken Road</em> redefines the crash game genre by blending <strong>skill-based real-time control</strong>, <strong>massive multiplier potential</strong>, and a <strong>powerful admin panel</strong> tailored for professional casino operators.</p>\r\n\r\n<p>Unlike traditional crash games driven purely by chance, <em>Chicken Road</em> introduces <strong>manual gameplay mechanics</strong> where players actively guide their chicken through dynamic challenges&mdash;turning every round into a high-adrenaline experience.</p>\r\n\r\n<hr />\r\n<h2><strong>Why Chicken Road Stands Out</strong></h2>\r\n\r\n<ul>\r\n	<li>\r\n	<p><strong>Manual Control Gameplay:</strong> Skill meets strategy as players dodge obstacles in real time to achieve higher multipliers.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Advanced Admin Panel:</strong> Configure RTP, volatility, multipliers, game speed, max payouts, and bonus structures with precision.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Massive Reward Potential:</strong> Multipliers reaching up to <strong>x10,000</strong> for life-changing wins.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Cross-Platform Access:</strong> Instant browser play on <strong>Android, iOS, Windows, and macOS</strong>&mdash;no downloads or installations required.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>White-Label Ready:</strong> Customizable branding, color themes, and seamless casino integration with your own logo.</p>\r\n	</li>\r\n</ul>\r\n\r\n<hr />\r\n<h2><strong>How to Play</strong></h2>\r\n\r\n<ol>\r\n	<li>\r\n	<p><strong>Choose Mode:</strong> Select between <strong>Demo Mode</strong> (free play) or <strong>Real-Money Mode</strong>.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Pick Your Style:</strong> Play <strong>Auto Mode</strong> for traditional crash mechanics or <strong>Manual Mode</strong> for full control.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Dodge &amp; Multiply:</strong> Stay in the game as long as possible, avoiding obstacles and increasing your multiplier.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Cash Out Before the Crash:</strong> Secure your winnings anytime&mdash;multipliers go up to <strong>x10,000</strong>.</p>\r\n	</li>\r\n</ol>\r\n\r\n<hr />\r\n<h2><strong>For Casino Operators</strong></h2>\r\n\r\n<ul>\r\n	<li>\r\n	<p><strong>Full Game Customization:</strong> Adjust RTP, speed, difficulty, and payout limits.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Real-Time Analytics:</strong> Track player activity, bets, profits, and engagement metrics.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Seamless Integration:</strong> Supports <strong>API</strong>, <strong>iframe</strong>, or <strong>direct hosting</strong> for easy deployment.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Brand Flexibility:</strong> Multi-brand support with themes, languages, and currencies.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Advanced Security:</strong> Includes <strong>anti-cheat systems</strong>, <strong>fraud prevention</strong>, and <strong>secure payment gateway integration</strong>.</p>\r\n	</li>\r\n</ul>\r\n\r\n<hr />\r\n<h2><strong>Platform Compatibility</strong></h2>\r\n\r\n<ul>\r\n	<li>\r\n	<p><strong>Mobile-First Design:</strong> Fully optimized for Android and iPhone browsers&mdash;no app downloads needed.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Desktop-Ready:</strong> Smooth performance on Chrome, Safari, Firefox, Edge, and Opera.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Universal Access:</strong> Responsive across all screen sizes and devices.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Free Demo Access:</strong> Unlimited practice rounds before placing real bets.</p>\r\n	</li>\r\n</ul>\r\n\r\n<hr />\r\n<h2><strong>Special Features &amp; Add-Ons</strong></h2>\r\n\r\n<ul>\r\n	<li>\r\n	<p><strong>Exclusive Player Bonuses:</strong> Welcome offers, free spins, and deposit-based rewards.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Comprehensive Admin Dashboard:</strong> Manage revenue, promotions, and live gameplay settings in real time.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Dynamic Gameplay Modes:</strong> Choose between auto crash, manual control, and tournament modes.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Secure Payment Processing:</strong> Supports <strong>crypto, fiat, and hybrid transactions</strong>.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Multi-Language &amp; Currency Support:</strong> Localized for international audiences.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Engagement Tools:</strong> Integrated chat, leaderboards, and referral systems.</p>\r\n	</li>\r\n	<li>\r\n	<p><strong>Flexible Hosting Options:</strong> Choose between <strong>cloud-based</strong> or <strong>on-premise hosting</strong>.</p>\r\n	</li>\r\n</ul>\r\n\r\n<hr />\r\n<h2><strong>Why Choose Chicken Road</strong></h2>\r\n\r\n<p>Whether you&rsquo;re a <strong>player seeking thrill-packed experiences</strong> or a <strong>casino operator aiming to deliver innovation and profitability</strong>, <em>Chicken Road</em> offers unmatched excitement, flexibility, and control.</p>\r\n\r\n<p>With <strong>manual skill mechanics</strong>, <strong>real-time multipliers</strong>, and a <strong>feature-rich operator dashboard</strong>, <em>Chicken Road</em> represents the next evolution in crash gaming&mdash;where <strong>skill, luck, and strategy unite</strong>.</p>\r\n\r\n<hr />\r\n<h2><strong>Ready to Take Flight?</strong></h2>\r\n\r\n<p><strong>Chicken Road by InOut Games</strong> empowers both players and operators&mdash;bringing together control, excitement, and limitless potential in one revolutionary iGaming experience.</p>\r\n', 'Chicken Road is a revolutionary crash game featuring manual control gameplay and comprehensive admin panel. Players control their chicken in real-time, dodging obstacles for multipliers up to x10,000. The platform includes full casino operator tools with customizable RTP, game speed settings, and real-time analytics. Cross-platform compatible with instant browser play on mobile and desktop devices.', 8, 16999.00, 15999.00, '1754907598_ChickenRoad-game-SOURCE-CODE.png', '[\"1769724106_gallery_0_Screenshot_2026-01-30_032936.png\",\"1769724106_gallery_1_Screenshot_2026-01-30_032952.png\",\"1769724106_gallery_2_Screenshot_2026-01-30_033103.png\",\"1769724106_gallery_3_Screenshot_2026-01-30_033115.png\"]', 'https://youtu.be/Ou8nquRqsyA', 'Bootstrap, Laravel, jQuery.', '1. Multi-interval betting games (3, 5, 10, 15, 20 minute cycles)\r\n2. Real-time game results with automated winner calculation\r\n3. Digital wallet system with real-time balance tracking\r\n4. UPI payment gateways (Paytm, PhonePe, Google Pay, BHIM)\r\n5. Multi-level referral program with commission system\r\n6. Responsive mobile-first design\r\n7. AES-256-CBC encryption for secure transactions\r\n8. Instant withdrawal system with bank integration\r\n9. Live game periods with countdown timers\r\n10. Comprehensive admin dashboard with analytics\r\n11. Color and number prediction games\r\n12. Welcome bonuses and reward system\r\n13. QR code payment processing\r\n14. User dashboard with complete account overview\r\n15. Automated commission calculations and distribution\r\n16. Real-time notifications and alerts\r\n17. Transaction history and detailed financial records\r\n18. Customer support and complaint management system\r\n19. Game history and statistics tracking\r\n20. Progressive Web App (PWA) capabilities', 'Operating System: Linux (Ubuntu 18.04+ or CentOS 7+)\r\nWeb Server: Apache 2.4+ or Nginx 1.14+\r\nPHP Version: PHP 7.4+ (Tested with PHP 8.3.22)\r\nDatabase: MySQL 5.7+ or MariaDB 10.3+ (Tested with MariaDB 10.11.13)\r\nMemory: 2GB RAM minimum\r\nStorage: 10GB available disk space\r\nSSL Certificate: Required for secure transactions', '92 MB', '1.0', 0, 'active', 0, '2025-08-11 12:05:39', '2026-01-30 03:31:46');

-- --------------------------------------------------------

--
-- Table structure for table `store_orders`
--

CREATE TABLE `store_orders` (
  `id` int(11) NOT NULL,
  `user_id` int(11) NOT NULL,
  `product_id` int(11) NOT NULL,
  `product_title` varchar(255) NOT NULL,
  `price` decimal(10,2) NOT NULL,
  `discount_amount` decimal(10,2) DEFAULT 0.00,
  `total_amount` decimal(10,2) NOT NULL,
  `payment_method` varchar(50) DEFAULT 'razorpay',
  `payment_status` enum('pending','completed','failed','cancelled') DEFAULT 'pending',
  `order_status` enum('processing','completed','cancelled') DEFAULT 'processing',
  `transaction_id` varchar(255) DEFAULT NULL,
  `razorpay_order_id` varchar(255) DEFAULT NULL,
  `razorpay_payment_id` varchar(255) DEFAULT NULL,
  `order_number` varchar(100) DEFAULT NULL,
  `download_expires_at` datetime DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

--
-- Dumping data for table `store_orders`
--

INSERT INTO `store_orders` (`id`, `user_id`, `product_id`, `product_title`, `price`, `discount_amount`, `total_amount`, `payment_method`, `payment_status`, `order_status`, `transaction_id`, `razorpay_order_id`, `razorpay_payment_id`, `order_number`, `download_expires_at`, `created_at`, `updated_at`) VALUES
(3, 54, 17, '234324324', 911.00, 0.00, 37.76, 'razorpay', 'completed', 'completed', 'pay_RNOr5GzQ2iDnUM', 'order_RNOpvui464vaQw', 'pay_RNOr5GzQ2iDnUM', 'ORD-20250929-C3F324', '2026-09-29 13:25:49', '2025-09-29 07:54:28', '2025-09-29 07:55:49');

-- --------------------------------------------------------

--
-- Table structure for table `users`
--

CREATE TABLE `users` (
  `id` int(11) NOT NULL,
  `first_name` varchar(50) NOT NULL,
  `last_name` varchar(50) NOT NULL,
  `username` varchar(50) NOT NULL,
  `email` varchar(100) NOT NULL,
  `phone` varchar(20) DEFAULT NULL,
  `address` varchar(255) DEFAULT NULL,
  `password` varchar(255) NOT NULL,
  `profile_picture` varchar(255) DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp(),
  `gender` enum('Male','Female','Other') DEFAULT NULL,
  `dob` varchar(11) DEFAULT NULL,
  `citizenship` varchar(100) DEFAULT NULL,
  `alternate_phone` varchar(20) DEFAULT NULL,
  `kyc_document` varchar(255) DEFAULT NULL,
  `profile_locked` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Profile lock status: 0=unlocked, 1=locked',
  `google_id` varchar(255) DEFAULT NULL,
  `oauth_uid` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

--
-- Dumping data for table `users`
--

INSERT INTO `users` (`id`, `first_name`, `last_name`, `username`, `email`, `phone`, `address`, `password`, `profile_picture`, `created_at`, `gender`, `dob`, `citizenship`, `alternate_phone`, `kyc_document`, `profile_locked`, `google_id`, `oauth_uid`) VALUES
(51, 'Banibrata', 'Debnath', 'banibratadebnath1746', 'agtscoreplus@gmail.com', '8787340650', 'S/O Binoy Chandra Debnath,\r\nNear Nandan Kanan I.C.D.S Center.\r\nVTC: Sub Div Sabroom,\r\nDistrict: South Tripura,\r\nState: Tripura,\r\nPIN Code: 799145', '', 'profile_51_1752749084.jpeg', '2025-06-01 16:22:45', 'Male', '1996-01-21', 'India', '8787340650', 'kyc_51_1752749084.jpeg', 0, NULL, '114964292867231985218'),
(52, 'yr photography', 'sunsa 07', 'yr photographysunsa 078970', 'sb5831436@gmail.com', NULL, NULL, '', NULL, '2025-06-03 08:10:56', NULL, NULL, NULL, NULL, NULL, 0, NULL, '103433308757146688057'),
(53, 'Hacker', '2.0', 'hacker2.08810', 'tannnifar@gmail.com', '8294426794', 'CITY. FORBESGANJ , BIHAR', '', 'profile_53_1750318617.jpg', '2025-06-03 14:30:11', 'Male', '2003-11-30', 'india', '8294426794', '6853bdb200572_abhishekaadharcopy.jpg', 1, NULL, '114013003376164896439'),
(56, 'Aditya', 'Das', 'adityadas2501', 'adityadigital200@gmail.com', '7085276770', 'Dhaleshwar Road No-4, Agartala, Tripura', '', 'profile_56_1750965392.jpg', '2025-06-26 18:52:02', 'Male', '1999-11-03', 'india', '7085276770', '686b7a118b8aa_IMG_5495.jpg', 1, NULL, '103574211955455993588'),
(58, 'Aparesh', 'De', 'apareshde1260', 'apareshde09@gmail.com', '9402305207', 'West Bank of Banamalipur Diggi\r\nAGARTALA\r\nTRIPURA WEST', '', 'profile_58_1752054693.jpg', '2025-07-09 09:42:25', 'Male', '1990-12-28', 'India', NULL, '686e3ab70d381_APARESHAADHAR.jpeg', 1, NULL, '114939781106743604915'),
(61, 'Mehadi', 'Hassan', 'mehadihassan7203', '2020mehadihassan@gmail.com', '8132887745', 'Sakaibari Dharmanagar North Tripura ', '', 'profile_61_1760544916.jpeg', '2025-10-11 17:01:24', 'Male', '2005-10-11', 'India', '6009858449', '68ea959deb13c_IMG_20251011_230009.jpg', 1, NULL, '117063291132231595706'),
(65, 'Panu', 'Dhadpa', 'panudhadpa3994', 'panudhadpa40@gmail.com', NULL, NULL, '', NULL, '2025-12-14 11:09:59', NULL, NULL, NULL, NULL, NULL, 0, NULL, '106636858466218061708'),
(66, 'Zack', 'world', 'zackworld1798', 'gauravzack@gmail.com', NULL, NULL, '', NULL, '2026-03-03 13:23:28', NULL, NULL, NULL, NULL, NULL, 0, NULL, '101844894167473779321');

-- --------------------------------------------------------

--
-- Table structure for table `user_remember_tokens`
--

CREATE TABLE `user_remember_tokens` (
  `id` int(10) UNSIGNED NOT NULL,
  `user_id` int(11) NOT NULL,
  `token` varchar(255) NOT NULL,
  `expires_at` datetime NOT NULL,
  `ip_address` varchar(45) DEFAULT NULL,
  `user_agent` text DEFAULT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `updated_at` datetime DEFAULT NULL ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3 COLLATE=utf8mb3_general_ci;

-- --------------------------------------------------------

--
-- Table structure for table `video_testimonials`
--

CREATE TABLE `video_testimonials` (
  `id` int(11) NOT NULL,
  `name` varchar(100) NOT NULL,
  `role` varchar(100) NOT NULL,
  `thumbnail_url` varchar(255) NOT NULL,
  `video_url` varchar(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_general_ci;

--
-- Indexes for dumped tables
--

--
-- Indexes for table `admins`
--
ALTER TABLE `admins`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `email` (`email`),
  ADD KEY `idx_2fa_enabled` (`is_2fa_enabled`);

--
-- Indexes for table `admin_2fa_attempts`
--
ALTER TABLE `admin_2fa_attempts`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_admin_id` (`admin_id`),
  ADD KEY `idx_attempt_time` (`attempt_time`);

--
-- Indexes for table `admin_messages`
--
ALTER TABLE `admin_messages`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `blog_categories`
--
ALTER TABLE `blog_categories`
  ADD PRIMARY KEY (`id`),
  ADD KEY `slug` (`slug`);

--
-- Indexes for table `blog_posts`
--
ALTER TABLE `blog_posts`
  ADD PRIMARY KEY (`id`),
  ADD KEY `category_id` (`category_id`),
  ADD KEY `author_id` (`author_id`),
  ADD KEY `status` (`status`),
  ADD KEY `slug` (`slug`);

--
-- Indexes for table `blog_post_tags`
--
ALTER TABLE `blog_post_tags`
  ADD PRIMARY KEY (`id`),
  ADD KEY `post_id_tag_id` (`post_id`,`tag_id`);

--
-- Indexes for table `blog_tags`
--
ALTER TABLE `blog_tags`
  ADD PRIMARY KEY (`id`),
  ADD KEY `slug` (`slug`);

--
-- Indexes for table `cashfree_orders`
--
ALTER TABLE `cashfree_orders`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `order_id` (`order_id`),
  ADD KEY `payment_id` (`payment_id`),
  ADD KEY `user_id` (`user_id`);

--
-- Indexes for table `cron_jobs`
--
ALTER TABLE `cron_jobs`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `job_name` (`job_name`);

--
-- Indexes for table `cron_logs`
--
ALTER TABLE `cron_logs`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `email_otp_verification`
--
ALTER TABLE `email_otp_verification`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_email` (`email`),
  ADD KEY `idx_expires_at` (`expires_at`);

--
-- Indexes for table `employees`
--
ALTER TABLE `employees`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `faqs`
--
ALTER TABLE `faqs`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `images`
--
ALTER TABLE `images`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `messages`
--
ALTER TABLE `messages`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `offline_payments`
--
ALTER TABLE `offline_payments`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `offline_payment_settings`
--
ALTER TABLE `offline_payment_settings`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `online_payments`
--
ALTER TABLE `online_payments`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `password_reset_tokens`
--
ALTER TABLE `password_reset_tokens`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_password_reset_tokens_email` (`email`);

--
-- Indexes for table `payment_periods`
--
ALTER TABLE `payment_periods`
  ADD PRIMARY KEY (`id`),
  ADD KEY `project_order_id` (`project_order_id`);

--
-- Indexes for table `payment_security_keys`
--
ALTER TABLE `payment_security_keys`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `phone_otp_verification`
--
ALTER TABLE `phone_otp_verification`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_phone` (`phone`),
  ADD KEY `idx_expires_at` (`expires_at`);

--
-- Indexes for table `portfolio_projects`
--
ALTER TABLE `portfolio_projects`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `portfolio_project_images`
--
ALTER TABLE `portfolio_project_images`
  ADD PRIMARY KEY (`id`),
  ADD KEY `fk_project_id` (`project_id`);

--
-- Indexes for table `product_categories`
--
ALTER TABLE `product_categories`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `slug` (`slug`);

--
-- Indexes for table `product_downloads`
--
ALTER TABLE `product_downloads`
  ADD PRIMARY KEY (`id`),
  ADD KEY `order_id` (`order_id`),
  ADD KEY `user_id` (`user_id`);

--
-- Indexes for table `product_files`
--
ALTER TABLE `product_files`
  ADD PRIMARY KEY (`id`),
  ADD KEY `product_id` (`product_id`),
  ADD KEY `idx_storage_type` (`storage_type`);

--
-- Indexes for table `product_orders`
--
ALTER TABLE `product_orders`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `order_number` (`order_number`),
  ADD KEY `user_id` (`user_id`),
  ADD KEY `product_id` (`product_id`);

--
-- Indexes for table `project_orders`
--
ALTER TABLE `project_orders`
  ADD PRIMARY KEY (`id`);

--
-- Indexes for table `razorpay_orders`
--
ALTER TABLE `razorpay_orders`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `order_id` (`order_id`),
  ADD KEY `idx_razorpay_orders_nonce` (`nonce`),
  ADD KEY `idx_payment_id` (`payment_id`);

--
-- Indexes for table `settings`
--
ALTER TABLE `settings`
  ADD PRIMARY KEY (`key`);

--
-- Indexes for table `source_code_products`
--
ALTER TABLE `source_code_products`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `slug` (`slug`),
  ADD KEY `category_id` (`category_id`);

--
-- Indexes for table `store_orders`
--
ALTER TABLE `store_orders`
  ADD PRIMARY KEY (`id`),
  ADD KEY `user_id` (`user_id`),
  ADD KEY `product_id` (`product_id`),
  ADD KEY `payment_status` (`payment_status`),
  ADD KEY `order_status` (`order_status`),
  ADD KEY `razorpay_order_id` (`razorpay_order_id`),
  ADD KEY `razorpay_payment_id` (`razorpay_payment_id`);

--
-- Indexes for table `users`
--
ALTER TABLE `users`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `username` (`username`),
  ADD UNIQUE KEY `email` (`email`),
  ADD UNIQUE KEY `oauth_uid` (`oauth_uid`);

--
-- Indexes for table `user_remember_tokens`
--
ALTER TABLE `user_remember_tokens`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `token` (`token`),
  ADD KEY `user_id` (`user_id`),
  ADD KEY `expires_at` (`expires_at`),
  ADD KEY `idx_user_remember_tokens_user_id` (`user_id`),
  ADD KEY `idx_user_remember_tokens_token` (`token`),
  ADD KEY `idx_user_remember_tokens_expires` (`expires_at`);

--
-- Indexes for table `video_testimonials`
--
ALTER TABLE `video_testimonials`
  ADD PRIMARY KEY (`id`);

--
-- AUTO_INCREMENT for dumped tables
--

--
-- AUTO_INCREMENT for table `admins`
--
ALTER TABLE `admins`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=6;

--
-- AUTO_INCREMENT for table `admin_2fa_attempts`
--
ALTER TABLE `admin_2fa_attempts`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=54;

--
-- AUTO_INCREMENT for table `admin_messages`
--
ALTER TABLE `admin_messages`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=12;

--
-- AUTO_INCREMENT for table `blog_categories`
--
ALTER TABLE `blog_categories`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=7;

--
-- AUTO_INCREMENT for table `blog_posts`
--
ALTER TABLE `blog_posts`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=11;

--
-- AUTO_INCREMENT for table `blog_post_tags`
--
ALTER TABLE `blog_post_tags`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=57;

--
-- AUTO_INCREMENT for table `blog_tags`
--
ALTER TABLE `blog_tags`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=14;

--
-- AUTO_INCREMENT for table `cashfree_orders`
--
ALTER TABLE `cashfree_orders`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=15;

--
-- AUTO_INCREMENT for table `cron_jobs`
--
ALTER TABLE `cron_jobs`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=4;

--
-- AUTO_INCREMENT for table `cron_logs`
--
ALTER TABLE `cron_logs`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=288;

--
-- AUTO_INCREMENT for table `email_otp_verification`
--
ALTER TABLE `email_otp_verification`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=7;

--
-- AUTO_INCREMENT for table `employees`
--
ALTER TABLE `employees`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=5;

--
-- AUTO_INCREMENT for table `faqs`
--
ALTER TABLE `faqs`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=10;

--
-- AUTO_INCREMENT for table `images`
--
ALTER TABLE `images`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=40;

--
-- AUTO_INCREMENT for table `messages`
--
ALTER TABLE `messages`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=11;

--
-- AUTO_INCREMENT for table `offline_payments`
--
ALTER TABLE `offline_payments`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=17;

--
-- AUTO_INCREMENT for table `offline_payment_settings`
--
ALTER TABLE `offline_payment_settings`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=2;

--
-- AUTO_INCREMENT for table `online_payments`
--
ALTER TABLE `online_payments`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=61;

--
-- AUTO_INCREMENT for table `password_reset_tokens`
--
ALTER TABLE `password_reset_tokens`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=4;

--
-- AUTO_INCREMENT for table `payment_periods`
--
ALTER TABLE `payment_periods`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=344;

--
-- AUTO_INCREMENT for table `payment_security_keys`
--
ALTER TABLE `payment_security_keys`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=3;

--
-- AUTO_INCREMENT for table `phone_otp_verification`
--
ALTER TABLE `phone_otp_verification`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=11;

--
-- AUTO_INCREMENT for table `portfolio_projects`
--
ALTER TABLE `portfolio_projects`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=6;

--
-- AUTO_INCREMENT for table `portfolio_project_images`
--
ALTER TABLE `portfolio_project_images`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=9;

--
-- AUTO_INCREMENT for table `product_categories`
--
ALTER TABLE `product_categories`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=9;

--
-- AUTO_INCREMENT for table `product_downloads`
--
ALTER TABLE `product_downloads`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=7;

--
-- AUTO_INCREMENT for table `product_files`
--
ALTER TABLE `product_files`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT COMMENT 'Primary key', AUTO_INCREMENT=13;

--
-- AUTO_INCREMENT for table `product_orders`
--
ALTER TABLE `product_orders`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=25;

--
-- AUTO_INCREMENT for table `project_orders`
--
ALTER TABLE `project_orders`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=81;

--
-- AUTO_INCREMENT for table `razorpay_orders`
--
ALTER TABLE `razorpay_orders`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=100;

--
-- AUTO_INCREMENT for table `source_code_products`
--
ALTER TABLE `source_code_products`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=18;

--
-- AUTO_INCREMENT for table `store_orders`
--
ALTER TABLE `store_orders`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=4;

--
-- AUTO_INCREMENT for table `users`
--
ALTER TABLE `users`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=67;

--
-- AUTO_INCREMENT for table `user_remember_tokens`
--
ALTER TABLE `user_remember_tokens`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=7;

--
-- AUTO_INCREMENT for table `video_testimonials`
--
ALTER TABLE `video_testimonials`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=10;

--
-- Constraints for dumped tables
--

--
-- Constraints for table `admin_2fa_attempts`
--
ALTER TABLE `admin_2fa_attempts`
  ADD CONSTRAINT `admin_2fa_attempts_ibfk_1` FOREIGN KEY (`admin_id`) REFERENCES `admins` (`id`) ON DELETE CASCADE;

--
-- Constraints for table `blog_posts`
--
ALTER TABLE `blog_posts`
  ADD CONSTRAINT `fk_blog_category` FOREIGN KEY (`category_id`) REFERENCES `blog_categories` (`id`) ON DELETE SET NULL;

--
-- Constraints for table `payment_periods`
--
ALTER TABLE `payment_periods`
  ADD CONSTRAINT `fk_project_order` FOREIGN KEY (`project_order_id`) REFERENCES `project_orders` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

--
-- Constraints for table `portfolio_project_images`
--
ALTER TABLE `portfolio_project_images`
  ADD CONSTRAINT `fk_project_id` FOREIGN KEY (`project_id`) REFERENCES `portfolio_projects` (`id`) ON DELETE CASCADE;

--
-- Constraints for table `product_files`
--
ALTER TABLE `product_files`
  ADD CONSTRAINT `fk_file_product` FOREIGN KEY (`product_id`) REFERENCES `source_code_products` (`id`) ON DELETE CASCADE;

--
-- Constraints for table `source_code_products`
--
ALTER TABLE `source_code_products`
  ADD CONSTRAINT `fk_product_category` FOREIGN KEY (`category_id`) REFERENCES `product_categories` (`id`) ON DELETE CASCADE;

--
-- Constraints for table `user_remember_tokens`
--
ALTER TABLE `user_remember_tokens`
  ADD CONSTRAINT `user_remember_tokens_ibfk_1` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE;
COMMIT;

/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
