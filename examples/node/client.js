const baseUrl = process.env.SPARKLLM_BASE_URL || "http://127.0.0.1:11435/v1";
const apiKey = process.env.SPARKLLM_API_KEY || "local";
const model = process.env.SPARKLLM_MODEL || "deepseek-v4-flash";

async function main() {
  const response = await fetch(`${baseUrl}/chat/completions`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      authorization: `Bearer ${apiKey}`,
    },
    body: JSON.stringify({
      model,
      messages: [{ role: "user", content: "Scrivi un esempio Node.js" }],
      temperature: 0.4,
      max_tokens: 512,
    }),
  });

  if (!response.ok) {
    throw new Error(`${response.status} ${await response.text()}`);
  }
  console.log(await response.json());
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
