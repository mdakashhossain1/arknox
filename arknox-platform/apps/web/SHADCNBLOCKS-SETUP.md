# Shadcnblocks registry setup

Source: https://www.shadcnblocks.com/dashboard/api and https://www.shadcnblocks.com/shadcn-cli

1. Create an API key in the Shadcnblocks dashboard (API Keys) and put it in `.env.local` (git-ignored):

```
SHADCNBLOCKS_API_KEY=<your key>
```

2. Add the registry to `components.json`:

```json
{
  "registries": {
    "@shadcnblocks": {
      "url": "https://www.shadcnblocks.com/r/{style}/{name}",
      "headers": {
        "Authorization": "Bearer ${SHADCNBLOCKS_API_KEY}"
      }
    }
  }
}
```

3. Install a block:

```
npx shadcn@latest add @shadcnblocks/hero1
npx shadcn add @shadcnblocks/<block>
```
