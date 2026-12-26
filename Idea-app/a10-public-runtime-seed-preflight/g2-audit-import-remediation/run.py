#!/usr/bin/env python3
"""G2 frozen driver import-only remediation; no edits to candidate/teacher/audit."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = HERE.parent / "g2-fresh"
sys.path.insert(0, str(BASE))
import driver

def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ("acquire", "verify"):
        raise SystemExit("usage: run.py acquire|verify <original frozen arguments>")
    assert Path(driver.__file__).resolve() == BASE / "driver.py"
    assert not hasattr(driver.za, "json"), "frozen borrowed module wiring changed"
    assert driver.za.canonical is driver.t.canonical
    assert driver.za.sha is driver.t.sha
    assert driver.za.worlds is driver.t.worlds
    assert driver.za.signature_label is driver.t.signature_label
    assert driver.za.TRAIN_WINDOW == driver.t.TRAIN_WINDOW
    # The frozen audit module _value calls json.loads but omitted its import.
    # Supply exactly that stdlib binding; no function/teacher/fixture changes.
    driver.za.json = json
    mode = sys.argv.pop(1)
    if mode == "acquire":
        if "--phase" not in sys.argv or sys.argv[sys.argv.index("--phase") + 1] != "z":
            raise SystemExit("remediation acquisition applies only to failed Z stage")
        driver.main()
    else:
        import verify
        assert Path(verify.__file__).resolve() == BASE / "verify.py"
        assert verify.za is driver.za
        verify.main()

if __name__ == "__main__":
    main()
