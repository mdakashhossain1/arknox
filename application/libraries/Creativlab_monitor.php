<?php
defined('BASEPATH') or exit('No direct script access allowed');

/**
 * Creativlab_monitor
 *
 * Wraps all ArknoxMonitor API calls from the CreativLab Laravel site.
 * Every method returns the decoded JSON array, or ['error' => '...'] on failure.
 */
class Creativlab_monitor
{
    private string $base;
    private string $secret;

    public function __construct()
    {
        $CI =& get_instance();
        $CI->config->load('creativlab', true);
        $this->base   = rtrim($CI->config->item('creativlab_monitor_url',   'creativlab'), '/');
        $this->secret = $CI->config->item('creativlab_monitor_secret', 'creativlab');
    }

    // ── public methods ──────────────────────────────────────────────────────

    public function health(): array
    {
        return $this->get('health');
    }

    public function usage(int $year, int $month): array
    {
        return $this->get("usage?year={$year}&month={$month}");
    }

    public function usage_daily(int $days = 30): array
    {
        return $this->get("usage/daily?days={$days}");
    }

    public function invoice(int $year, int $month): array
    {
        return $this->get("invoice?year={$year}&month={$month}");
    }

    public function invoices(): array
    {
        return $this->get('invoices');
    }

    public function generate_invoice(int $year, int $month): array
    {
        return $this->post('invoice/generate', ['year' => $year, 'month' => $month]);
    }

    public function mark_paid(int $year, int $month): array
    {
        return $this->post('invoice/mark-paid', ['year' => $year, 'month' => $month]);
    }

    public function mark_unpaid(int $year, int $month): array
    {
        return $this->post('invoice/mark-unpaid', ['year' => $year, 'month' => $month]);
    }

    public function r2_usage(int $year, int $month): array
    {
        return $this->get("r2/usage?year={$year}&month={$month}");
    }

    public function r2_estimate(int $year, int $month): array
    {
        return $this->get("r2/estimate?year={$year}&month={$month}");
    }

    public function r2_daily(int $days = 30): array
    {
        return $this->get("r2/usage/daily?days={$days}");
    }

    public function r2_summary(): array
    {
        return $this->get('r2/summary');
    }

    public function redis_usage(int $year, int $month): array
    {
        return $this->get("redis/usage?year={$year}&month={$month}");
    }

    public function redis_daily(int $days = 30): array
    {
        return $this->get("redis/usage/daily?days={$days}");
    }

    // ── private HTTP helpers ─────────────────────────────────────────────────

    private function get(string $path): array
    {
        return $this->request($path);
    }

    private function post(string $path, array $body): array
    {
        return $this->request($path, $body);
    }

    private function request(string $path, ?array $body = null): array
    {
        $headers = ['Accept: application/json', 'X-Monitor-Token: ' . $this->secret];
        $opts    = [
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_FOLLOWLOCATION => true,
            CURLOPT_TIMEOUT        => 8,
            CURLOPT_HTTPHEADER     => $headers,
        ];
        if ($body !== null) {
            $opts[CURLOPT_POST]       = true;
            $opts[CURLOPT_POSTFIELDS] = json_encode($body);
            $opts[CURLOPT_HTTPHEADER] = array_merge($headers, ['Content-Type: application/json']);
        }

        $ch = curl_init("{$this->base}/{$path}");
        curl_setopt_array($ch, $opts);
        $response = curl_exec($ch);
        $code     = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        $error    = curl_error($ch);
        curl_close($ch);

        if ($response === false) {
            return ['error' => 'Could not reach CreativLab API: ' . $error];
        }
        return json_decode($response, true) ?? ['error' => "Invalid response (HTTP {$code})"];
    }
}
