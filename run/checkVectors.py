#!/usr/bin/env python3
"""
Prueft ein Programm gegen Testvektoren im TRACTOR-Format.

Programm und Vektordatei unten bei "Hier eintragen" setzen und starten:
    python3 pruefe_vektoren.py

Oder beides beim Aufruf angeben (ueberschreibt die Eintraege unten):
    python3 pruefe_vektoren.py ./wordfreq_c wordfreq/test_vectors.json
    python3 pruefe_vektoren.py target/debug/wordfreq wordfreq/test_vectors.json -v

Als Vektoren gehen:
  - eine JSON-Datei mit vielen Vektoren {"name": {...}, ...} (wie in diesem Projekt)
  - eine JSON-Datei mit genau einem Vektor
  - ein Ordner mit je einem Vektor pro .json-Datei (wie im TRACTOR-Korpus)

Exit-Code: 0 = alle bestanden, 1 = mindestens einer nicht, 2 = Aufruf-Fehler.
Braucht nur die Python-Standardbibliothek.
"""
import argparse
import difflib
import json
import os
import re
import shlex
import signal
import subprocess
import sys
from pathlib import Path

# ---- Hier eintragen ---------------------------------------------------------
PROGRAMM = "./wordfreq_c"                 # Pfad zum Programm, z. B. target/debug/wordfreq
VEKTOREN = "wordfreq/test_vectors.json"   # passende Vektordatei oder Vektorordner
TIMEOUT = 10                              # Sekunden pro Vektor
# -----------------------------------------------------------------------------


def lade_vektoren(pfad):
    """Liefert eine Liste von (name, vektor)."""
    p = Path(pfad)
    if p.is_dir():
        paare = []
        for f in sorted(p.iterdir()):
            if f.suffix == ".json":
                paare.append((f.stem, json.loads(f.read_text(encoding="utf-8"))))
            elif f.is_dir():
                print(f"  Hinweis: Ordner-Vektor {f.name} braucht ein setup-Skript, wird ignoriert")
        return paare
    daten = json.loads(p.read_text(encoding="utf-8"))
    if "stdout" in daten or "argv" in daten or "rc" in daten:  # Datei mit genau einem Vektor
        return [(p.stem, daten)]
    return list(daten.items())


def passt(erwartet, bekommen_bytes):
    """Vergleicht eine Ausgabe mit {"pattern": ..., "is_regex": ...}."""
    muster = erwartet.get("pattern", "")
    if erwartet.get("is_regex", False):
        return re.search(muster, bekommen_bytes.decode("utf-8", "replace")) is not None
    return bekommen_bytes == muster.encode("utf-8")  # exakt, Byte fuer Byte


def kurzer_diff(erwartet, bekommen_bytes, max_zeilen):
    soll = erwartet.get("pattern", "").splitlines(keepends=True)
    ist = bekommen_bytes.decode("utf-8", "replace").splitlines(keepends=True)
    zeilen = list(difflib.unified_diff(soll, ist, "erwartet", "bekommen", n=1))
    if max_zeilen and len(zeilen) > max_zeilen:
        zeilen = zeilen[:max_zeilen] + [f"... ({len(zeilen) - max_zeilen} weitere Zeilen, -v zeigt alles)\n"]
    return "".join("        " + z.rstrip("\n") + "\n" for z in zeilen)


def pruefe(programm, name, v, timeout, ausfuehrlich):
    """Gibt (status, text) zurueck, status ist OK, FAIL oder SKIP."""
    if "has_ub" in v:
        return "SKIP", f"undefiniertes Verhalten ({v['has_ub']}), laut Vektor auszulassen"
    if "lib_state_in" in v or "returns" in v:
        return "SKIP", "Bibliotheks-Test, braucht den TRACTOR-Runner"

    env = dict(os.environ, **v.get("env", {}))
    try:
        r = subprocess.run(programm + v.get("argv", []),
                           input=v.get("stdin", "").encode("utf-8"),
                           capture_output=True, timeout=timeout, env=env)
    except subprocess.TimeoutExpired:
        return "FAIL", f"Zeitlimit von {timeout} s ueberschritten (Endlosschleife?)"

    gruende, details = [], ""
    rc_soll = v.get("rc", 0)
    if r.returncode != rc_soll:
        if r.returncode < 0:
            sig = signal.Signals(-r.returncode).name
            gruende.append(f"abgestuerzt mit {sig} (erwartet rc {rc_soll})")
        else:
            gruende.append(f"rc {r.returncode} statt {rc_soll}")
    fehler = r.stderr.decode("utf-8", "replace").splitlines()
    for i, z in enumerate(fehler):
        if "panicked at" in z:  # Rust: "thread 'main' panicked at datei.rs:6:39:" + Meldung
            ort = z.split("panicked at", 1)[1].strip().rstrip(":")
            meldung = fehler[i + 1].strip() if i + 1 < len(fehler) else ""
            gruende.append(f"Rust-Panic: {meldung} ({ort})" if meldung else f"Rust-Panic ({ort})")
            break
    for kanal, bekommen in (("stdout", r.stdout), ("stderr", r.stderr)):
        if kanal in v and not passt(v[kanal], bekommen):  # fehlt der Kanal im Vektor, wird er nicht geprueft
            gruende.append(f"{kanal} weicht ab")
            if not v[kanal].get("is_regex", False):
                details += kurzer_diff(v[kanal], bekommen, 0 if ausfuehrlich else 12)
    if not gruende:
        return "OK", ""
    if r.stderr and "stderr weicht ab" not in gruende:  # z. B. Panic-Meldung zeigen
        zeilen = r.stderr.decode("utf-8", "replace").splitlines()
        if not ausfuehrlich and len(zeilen) > 3:
            zeilen = zeilen[:3] + ["..."]
        details += "        stderr:\n" + "".join("        | " + z + "\n" for z in zeilen)
    return "FAIL", "; ".join(gruende) + ("\n" + details.rstrip("\n") if details else "")


def main():
    ap = argparse.ArgumentParser(description="Prueft ein Programm gegen Testvektoren.")
    ap.add_argument("programm", nargs="?", default=PROGRAMM)
    ap.add_argument("vektoren", nargs="?", default=VEKTOREN)
    ap.add_argument("-t", "--timeout", type=float, default=TIMEOUT)
    ap.add_argument("-v", "--ausfuehrlich", action="store_true",
                    help="vollstaendige Unterschiede und stderr zeigen")
    args = ap.parse_args()

    programm = shlex.split(args.programm)  # erlaubt auch z. B. "cargo run -q --"
    if not programm:
        print("Kein Programm angegeben.", file=sys.stderr)
        sys.exit(2)
    if Path(programm[0]).is_dir():
        print(f"{programm[0]} ist ein Ordner, kein Programm.", file=sys.stderr)
        sys.exit(2)
    if not Path(args.vektoren).exists():
        print(f"Vektoren nicht gefunden: {args.vektoren}", file=sys.stderr)
        sys.exit(2)
    vektoren = lade_vektoren(args.vektoren)
    print(f"Programm: {args.programm}\nVektoren: {args.vektoren} ({len(vektoren)})\n")

    zaehler = {"OK": 0, "FAIL": 0, "SKIP": 0}
    for name, v in vektoren:
        try:
            status, text = pruefe(programm, name, v, args.timeout, args.ausfuehrlich)
        except (FileNotFoundError, PermissionError) as e:
            print(f"Programm nicht ausfuehrbar: {args.programm} ({e.strerror})", file=sys.stderr)
            sys.exit(2)
        zaehler[status] += 1
        print(f"  {status:<5} {name}" + (f"  {text}" if text else ""))

    geprueft = zaehler["OK"] + zaehler["FAIL"]
    print(f"\n{zaehler['OK']}/{geprueft} bestanden"
          + (f", {zaehler['SKIP']} uebersprungen" if zaehler["SKIP"] else ""))
    sys.exit(0 if zaehler["FAIL"] == 0 else 1)


if __name__ == "__main__":
    main()