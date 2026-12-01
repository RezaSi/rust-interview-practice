# AI Configuration

The web UI's interview simulator has an AI assistant that reviews your code, gives hints and asks you interview questions, using Claude, Gemini or OpenAI. It's optional: without an API key, everything else works the same, and the assistant says how to turn it on.

## Setup

1. Get an API key from one provider:
   - Claude: [console.anthropic.com](https://console.anthropic.com/)
   - Gemini: [aistudio.google.com/apikey](https://aistudio.google.com/apikey), which has a free tier
   - OpenAI: [platform.openai.com/api-keys](https://platform.openai.com/api-keys)
2. Copy [`env.example`](env.example) to `web-ui/.env` and fill in the key:

   ```bash
   cp env.example web-ui/.env
   ```

   ```bash
   ANTHROPIC_API_KEY=sk-ant-...
   ```

3. Restart the web UI. It prints which provider and model it uses:

   ```text
   AI features: on, with Claude (claude-opus-5-5)
   ```

`.env` files are ignored by git, so the key stays on your machine. Variables set in your shell win over the ones in `.env`.

## Settings

| Variable | What it does |
|----------|--------------|
| `AI_PROVIDER` | `claude`, `gemini` or `openai`. Optional: without it, the web UI uses the first provider it has a key for, in that order. |
| `ANTHROPIC_API_KEY` | The key for Claude. `CLAUDE_API_KEY` works too. |
| `GEMINI_API_KEY` | The key for Gemini. |
| `OPENAI_API_KEY` | The key for OpenAI. |
| `AI_API_KEY` | A key for whichever provider `AI_PROVIDER` names, when its own variable isn't set. |
| `AI_MODEL` | A model other than the provider's default. |

The default models are `claude-opus-5-5` for Claude, `gemini-2.5-flash` for Gemini and `gpt-4o-mini` for OpenAI.

The variable names are the same as in the Go repository's web UI, so an existing `.env` from there works here.

## What the AI Features Do

Open **Interview Simulator** in the web UI, pick challenges and a time limit, and start the interview. The **AI Assistant** tab next to the problem has three buttons:

- **Get AI Code Review**: an overall score and a readability score, what an interviewer would say, issues with their type, severity and line, suggestions with examples, follow-up questions, and the time and space complexity, the way a senior Rust developer would review a pull request.
- **Hint Lv1 to Lv4**: four levels, from a subtle nudge to a detailed explanation with a little code. A hint never writes the whole solution.
- **Ask Interviewer Questions**: follow-up questions about your solution, on complexity, edge cases, ownership and the choices you made.

## What Gets Sent

Only when you press one of the AI Assistant's buttons, the web UI sends the challenge's description and the code in the editor to the provider you configured, directly from your machine. Nothing is sent anywhere else, and nothing is sent automatically.

## Costs

Each request is billed by the provider at its usual rates, unless you're on a free tier. A review is typically a few thousand tokens in and out.

## Troubleshooting

- **The AI Assistant says AI is off.** The web UI didn't find a key. Check the variable's name, check that `.env` is in the folder you start the web UI from (or its parent), and restart it.
- **"The AI provider answered 401".** The key is wrong or has been revoked.
- **"The model declined to answer this request".** The provider's safety checks stopped the request. Rephrasing the code's comments, or trying again, usually helps.
- **Requests time out.** The web UI waits up to three minutes for an answer; a slow network or an overloaded provider can take longer. Try again, or switch `AI_MODEL` to a faster model.
