# Synthetic scanner input: never execute.
import ssl
import subprocess
import yaml

# ruleid: python-no-shell-execution
subprocess.run("printf synthetic", shell=True)
# ok: python-no-shell-execution
subprocess.run(["printf", "synthetic"], check=True)

# ruleid: python-no-disabled-tls-verification
context = ssl._create_unverified_context()
# ok: python-no-disabled-tls-verification
context = ssl.create_default_context()

# ruleid: python-review-formatted-sql
database.execute(f"SELECT * FROM {table}")
# ruleid: python-review-formatted-sql
machine.execute(f"  select {column} from entries")
# ruleid: python-review-formatted-sql
database.executemany("INSERT INTO {} VALUES (?)".format(table), rows)
# ruleid: python-review-formatted-sql
database.execute("DELETE FROM entries WHERE id = %s" % identifier)
# ruleid: python-review-formatted-sql
database.executescript(f"""-- migration
    CREATE TABLE {table} (id INTEGER);
""")
# ok: python-review-formatted-sql
machine.execute(f"su user -c {command} 2>&1")
# ok: python-review-formatted-sql
installer.execute(f"{command} 2>&1 <<< '{stdin}'")
# ok: python-review-formatted-sql
node.execute(f"timeout 30 bash -c '{command}'", timeout=60)
# ok: python-review-formatted-sql
machine.execute(f"echo SELECT {column}")
# ok: python-review-formatted-sql
database.execute("SELECT * FROM entries WHERE id = ?", (identifier,))

# ruleid: python-no-unsafe-yaml
yaml.unsafe_load(document)
# ruleid: python-no-unsafe-yaml
yaml.load(document, Loader=yaml.UnsafeLoader)
# ok: python-no-unsafe-yaml
yaml.safe_load(document)
# ok: python-no-unsafe-yaml
yaml.load(document, Loader=yaml.SafeLoader)
