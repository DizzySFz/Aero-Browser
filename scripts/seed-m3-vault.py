# Insere entradas de demonstracao no cofre SQLite do perfil de captura.
# Uso: python seed-m3-vault.py <aero.db> <manifest.json>
# manifest: [{"domain": "...", "created_at": "...", "blob_file": "..."}]
import json
import sqlite3
import sys

db_path, manifest_path = sys.argv[1], sys.argv[2]
entries = json.load(open(manifest_path, encoding="utf-8"))
conn = sqlite3.connect(db_path)
for e in entries:
    blob = open(e["blob_file"], "rb").read()
    conn.execute(
        "INSERT INTO vault_entries(domain, blob, created_at) VALUES(?, ?, ?)",
        (e["domain"], blob, e["created_at"]),
    )
conn.commit()
conn.close()
print(f"vault_entries inseridos: {len(entries)}")
