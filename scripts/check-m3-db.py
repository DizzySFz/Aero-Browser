# Consulta o perfil SQLite do Aero e imprime um resumo JSON (pt-BR/ASCII).
# Uso: python check-m3-db.py <aero.db>
import json
import sqlite3
import sys

db_path = sys.argv[1]
conn = sqlite3.connect(db_path)
cur = conn.cursor()
out = {}
try:
    out["schema_version"] = cur.execute("PRAGMA user_version").fetchone()[0]
    out["meta"] = cur.execute("SELECT key, value FROM meta ORDER BY key").fetchall()
except Exception:
    out["schema_version"] = None
for table in ["bookmarks", "reading_list", "history", "downloads", "privacy_stats", "site_permissions", "vault_entries"]:
    try:
        out[table] = cur.execute(f"SELECT COUNT(*) FROM {table}").fetchone()[0]
    except Exception:
        out[table] = None
try:
    out["downloads_rows"] = [
        {"filename": r[0], "state": r[1], "received": r[2], "total": r[3], "path": r[4]}
        for r in cur.execute("SELECT filename, state, received_bytes, total_bytes, path FROM downloads ORDER BY id")
    ]
except Exception as e:
    out["downloads_rows"] = str(e)
try:
    out["vault_domains"] = [r[0] for r in cur.execute("SELECT domain FROM vault_entries ORDER BY id")]
except Exception as e:
    out["vault_domains"] = str(e)
conn.close()
print(json.dumps(out, ensure_ascii=True))
