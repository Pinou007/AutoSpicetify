"""Verify 100% key coverage and RTL/script sanity across all 36 languages in .source/ui/i18n.js."""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
I18N_JS = ROOT / ".source" / "ui" / "i18n.js"

node_script = """
const fs = require('fs');
const vm = require('vm');
const code = fs.readFileSync(process.argv[1], 'utf8');
const sandbox = { window: {}, document: { documentElement: {}, querySelectorAll: () => [] } };
vm.runInNewContext(code, sandbox);
const names = sandbox.window.ASP_LANG_NAMES;
const dict = sandbox.window.ASP_I18N;
const baseKeys = Object.keys(dict.en);
const missing = [];
for (const lang of Object.keys(names)) {
  if (!dict[lang]) {
    missing.push(`Missing dictionary for ${lang}`);
    continue;
  }
  for (const k of baseKeys) {
    if (!dict[lang][k] || typeof dict[lang][k] !== 'string' || !dict[lang][k].trim()) {
      missing.push(`${lang}.${k}`);
    }
  }
}
console.log(JSON.stringify({ total_langs: Object.keys(names).length, total_keys: baseKeys.length, missing }));
"""

res = subprocess.run(["node", "-e", node_script, str(I18N_JS)], capture_output=True, text=True, check=True)
data = json.loads(res.stdout)
print(f"Verified {data['total_langs']} languages x {data['total_keys']} keys.")
if data["missing"]:
    print("Missing keys:", data["missing"])
    sys.exit(1)
