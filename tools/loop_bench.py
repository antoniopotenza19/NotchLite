"""Finite NL34 fixture runner. No recording, GUI, model installation or automatic tuning."""
import argparse
import ctypes
from ctypes import wintypes
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time
import unicodedata
import wave

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "benchmarks" / "loop34" / "manifest.json"


def tokens(text):
    text = unicodedata.normalize("NFKC", text).casefold().replace("’", "'")
    return re.findall(r"\w+(?:'\w+)?", text)


def distance(a, b):
    previous = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        current = [i]
        for j, y in enumerate(b, 1):
            current.append(min(current[-1] + 1, previous[j] + 1, previous[j-1] + (x != y)))
        previous = current
    return previous[-1]


def score(fixture, text):
    reference, hypothesis = tokens(fixture["reference"]), tokens(text)
    joined = " " + " ".join(hypothesis) + " "
    contains = lambda term: " " + " ".join(tokens(term)) + " " in joined
    return {
        "wordErrorRate": distance(reference, hypothesis) / len(reference) if reference else None,
        "unexpectedWordsOnSilence": len(hypothesis) if not reference else None,
        "terms": {term: contains(term) for term in fixture.get("terms", [])},
        "negations": {term: contains(term) for term in fixture.get("negations", [])},
        "unrelatedGlossaryTerms": {term: contains(term) for term in fixture.get("unrelatedTerms", [])},
        "semanticCorrectnessCertified": False,
    }


def load_manifest():
    data = json.loads(MANIFEST.read_text(encoding="utf-8"))
    assert data["schemaVersion"] == 1 and data["maximumUsefulAiRequests"] == 3
    seen = set()
    for fixture in data["audioFixtures"]:
        if fixture["id"] in seen or fixture["suite"] not in ("development", "holdout"):
            raise ValueError("Invalid fixture identity or suite")
        seen.add(fixture["id"])
        path = (MANIFEST.parent / fixture["file"]).resolve()
        if not path.is_relative_to(MANIFEST.parent.resolve()):
            raise ValueError("Fixture escaped benchmark directory")
        if hashlib.sha256(path.read_bytes()).hexdigest() != fixture["sha256"]:
            raise ValueError("Fixture hash mismatch: " + fixture["id"])
        with wave.open(str(path), "rb") as wav:
            if (wav.getnchannels(), wav.getsampwidth(), wav.getframerate()) != (1, 2, 16000):
                raise ValueError("Expected mono PCM16 16 kHz")
            if not 0 < wav.getnframes() <= 128000:
                raise ValueError("Fixture exceeds diagnostic duration")
    return data


class MemorySampler:
    """Sample runner child tree; never infer GPU memory or shared daemon use."""
    def __init__(self, pid):
        self.pids = {pid}
        self.working = self.private = 0
        self.samples = 0
        self.available = os.name == "nt"
        if not self.available:
            return
        self.kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        self.psapi = ctypes.WinDLL("psapi", use_last_error=True)
        self.kernel.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
        self.kernel.OpenProcess.restype = wintypes.HANDLE
        self.kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        self.psapi.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]

    def sample(self):
        if not self.available:
            return
        class Entry(ctypes.Structure):
            _fields_ = [("size", wintypes.DWORD), ("usage", wintypes.DWORD), ("pid", wintypes.DWORD),
                        ("heap", ctypes.c_size_t), ("module", wintypes.DWORD), ("threads", wintypes.DWORD),
                        ("parent", wintypes.DWORD), ("priority", wintypes.LONG), ("flags", wintypes.DWORD),
                        ("exe", wintypes.WCHAR * 260)]
        class Counters(ctypes.Structure):
            _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
                (name, ctypes.c_size_t) for name in ("peakWorking", "working", "peakPaged", "paged",
                "peakNonpaged", "nonpaged", "pagefile", "peakPagefile", "private")]
        self.kernel.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(Entry)]
        self.kernel.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(Entry)]
        snapshot = self.kernel.CreateToolhelp32Snapshot(2, 0)
        if snapshot != ctypes.c_void_p(-1).value:
            try:
                item, pairs = Entry(), []
                item.size = ctypes.sizeof(item)
                ok = self.kernel.Process32FirstW(snapshot, ctypes.byref(item))
                while ok:
                    pairs.append((item.pid, item.parent))
                    ok = self.kernel.Process32NextW(snapshot, ctypes.byref(item))
                for _ in range(8):
                    previous = len(self.pids)
                    self.pids.update(pid for pid, parent in pairs if parent in self.pids)
                    if len(self.pids) == previous:
                        break
            finally:
                self.kernel.CloseHandle(snapshot)
        working = private = observed = 0
        for pid in self.pids:
            handle = self.kernel.OpenProcess(0x410, False, pid)
            if not handle:
                continue
            try:
                counters = Counters()
                counters.cb = ctypes.sizeof(counters)
                if self.psapi.GetProcessMemoryInfo(handle, ctypes.byref(counters), counters.cb):
                    working += counters.working
                    private += counters.private
                    observed += 1
            finally:
                self.kernel.CloseHandle(handle)
        if observed:
            self.samples += 1
            self.working = max(self.working, working)
            self.private = max(self.private, private)

    def report(self):
        return {"scope": "sampled diagnostic process and descendants, possibly a newly launched daemon; excludes pre-existing shared daemon, GPU VRAM, installed idle app",
                "intervalMillis": 50, "samples": self.samples,
                "maximumSampledWorkingSetBytes": self.working if self.samples else None,
                "maximumSampledPrivateCommitBytes": self.private if self.samples else None}


def invoke(binary, args, directory, label, timeout=120):
    start = time.monotonic()
    with (directory / (label + ".stdout")).open("wb") as stdout, (directory / (label + ".stderr")).open("wb") as stderr:
        process = subprocess.Popen([str(binary), *args], stdout=stdout, stderr=stderr,
                                   creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        memory = MemorySampler(process.pid)
        timed_out = False
        while process.poll() is None:
            memory.sample()
            if time.monotonic() - start > timeout:
                # Only this finite diagnostic and its descendants; no running app/daemon.
                if os.name == "nt":
                    subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                   creationflags=subprocess.CREATE_NO_WINDOW, check=False)
                else:
                    process.kill()
                timed_out = True
                break
            time.sleep(.05)
        process.wait(timeout=5)
    elapsed = round((time.monotonic() - start) * 1000)
    lines = (directory / (label + ".stdout")).read_text(encoding="utf-8", errors="replace").splitlines()
    objects = []
    for line in lines:
        try:
            value = json.loads(line)
            if isinstance(value, dict):
                objects.append(value)
        except ValueError:
            pass
    result = objects[-1] if objects else None
    return {"exitCode": process.returncode, "timedOut": timed_out, "wallMillis": elapsed,
            "memory": memory.report(), "diagnostic": result,
            "passed": process.returncode == 0 and not timed_out and result is not None}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", choices=["development", "holdout"], default="development")
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--output", type=Path, required=True, help="New evidence directory")
    parser.add_argument("--enable-stt", action="store_true", help="Run file-only Whisper with installed profile")
    parser.add_argument("--enable-ai", action="store_true", help="Use subscription: max 3 useful samples, one static seed")
    parser.add_argument("--warm-ai", action="store_true", help="With --enable-ai, compare two fixed questions sharing one static seed")
    parser.add_argument("--vocabulary", default="", help="Session glossary; compare baseline then this value")
    options = parser.parse_args(argv)
    if options.warm_ai and not options.enable_ai:
        parser.error("--warm-ai also requires explicit --enable-ai")
    if len(options.vocabulary.encode("utf-8")) > 512 or any(unicodedata.category(c) == "Cc" or c in "\u2028\u2029" for c in options.vocabulary):
        parser.error("Glossary must be <=512 UTF-8 bytes and contain no control characters")
    if (options.enable_stt or options.enable_ai) and (not options.binary or not options.binary.is_file()):
        parser.error("An existing --binary is required for execution")
    manifest = load_manifest()  # Validate all inputs before any process or evidence mutation.
    output = options.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    report = {"schemaVersion": 1, "suite": options.suite, "manifestSha256": hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
              "binarySha256": hashlib.sha256(options.binary.read_bytes()).hexdigest() if options.binary else None,
              "audioCaptured": False, "guiOpened": False, "aiExplicitlyEnabled": options.enable_ai,
              "maximumUsefulAiRequests": 3, "stagesAreIndependent": True, "automaticAdoption": False,
              "fixtureSelectionValidated": True, "asr": [], "ai": None}
    if options.enable_stt:
        for fixture in manifest["audioFixtures"]:
            if fixture["suite"] != options.suite:
                continue
            variants = [("baseline", "")]
            if options.vocabulary:
                variants.append(("vocabulary", options.vocabulary))
            for name, vocabulary in variants:
                result = invoke(options.binary.resolve(), ["--call-transcription-check",
                    str((MANIFEST.parent / fixture["file"]).resolve()), fixture["language"], vocabulary],
                    output, fixture["id"] + "-" + name)
                if result["diagnostic"]:
                    result["quality"] = score(fixture, result["diagnostic"].get("text", ""))
                report["asr"].append({"fixture": fixture["id"], "variant": name,
                    "vocabularyUtf8Bytes": len(vocabulary.encode("utf-8")),
                    "vocabularySha256": hashlib.sha256(vocabulary.encode("utf-8")).hexdigest(),
                    "maxContext": 224 if vocabulary else 0,
                    "treatment": "bounded-context-plus-prompt" if vocabulary else "context0-no-prompt", **result})
    if options.enable_ai:
        diagnostic_args = ["--call-loop-warm-check"] if options.warm_ai else ["--call-loop-check", options.suite]
        report["ai"] = invoke(options.binary.resolve(), diagnostic_args, output, "ai")
        report["ai"]["preparedSeedReuse"] = options.warm_ai
        diagnostic = report["ai"]["diagnostic"] or {}
        count = diagnostic.get("usefulRequests")
        report["ai"]["budgetVerified"] = isinstance(count, int) and 0 <= count <= 3
        report["ai"]["semanticReviewRequired"] = ([suite + ": " + criterion
            for suite in ("development", "holdout") for criterion in manifest["aiFixtures"][suite]["reviewCriteria"]]
            if options.warm_ai else manifest["aiFixtures"][options.suite]["reviewCriteria"])
        report["ai"]["passed"] &= report["ai"]["budgetVerified"] and diagnostic.get("diagnosticPassed") is True
    report["passed"] = all(r["passed"] for r in report["asr"]) and (report["ai"] is None or report["ai"]["passed"])
    (output / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({"report": str(output / "report.json"), "passed": report["passed"],
                      "asrRuns": len(report["asr"]), "aiEnabled": options.enable_ai}))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
