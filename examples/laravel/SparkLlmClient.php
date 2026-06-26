<?php

namespace App\Services;

use Illuminate\Support\Facades\Http;

class SparkLlmClient
{
    public function chat(string $prompt): array
    {
        return Http::withToken(config('services.sparkllm.api_key'))
            ->post(config('services.sparkllm.base_url').'/chat/completions', [
                'model' => config('services.sparkllm.model'),
                'messages' => [
                    ['role' => 'user', 'content' => $prompt],
                ],
                'temperature' => 0.4,
                'max_tokens' => 2048,
            ])
            ->throw()
            ->json();
    }
}
