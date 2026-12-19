const fs = require('fs'), os = require('os'), path = require('path');
const home = path.join(os.homedir(), '.claude');
const portable = (s) => s.replace(/C:(\\\\|\\|\/)Users\1[^\\\/"]+\1\.claude/g, '$HOME/.claude').replace(/(\$HOME\/\.claude[^"]*)/g, (m) => m.replace(/\\+/g, '/'));
const local = JSON.parse(fs.readFileSync(path.join(home, 'settings.local.json'), 'utf8'));
const user = JSON.parse(fs.readFileSync(path.join(home, 'settings.json'), 'utf8'));
const hooks = {};
for (const [event, groups] of Object.entries(local.hooks || {}))
  hooks[event] = groups.map((g) => ({ ...g, hooks: g.hooks.map((h) => ({ ...h, command: portable(h.command) })) }));
for (const g of user.hooks.UserPromptSubmit || [])
  for (const h of g.hooks) {
    const text = /Write-Output\s+'([\s\S]*)'/.exec(h.command);
    if (text) (hooks.UserPromptSubmit ||= []).push({ hooks: [{ type: 'command', command: `echo '${text[1].replace(/''/g, "'").replace(/'/g, "'\\''")}'` }] });
  }
fs.writeFileSync(path.join(__dirname, 'home', 'settings.json'), JSON.stringify({ includeCoAuthoredBy: false, hooks }, null, 2) + '\n');
fs.writeFileSync(path.join(__dirname, '..', 'settings.json'), JSON.stringify({ enabledPlugins: user.enabledPlugins, extraKnownMarketplaces: Object.fromEntries(Object.entries(user.extraKnownMarketplaces).filter(([name]) => Object.keys(user.enabledPlugins).some((p) => user.enabledPlugins[p] && p.endsWith('@' + name)))) }, null, 2) + '\n');
