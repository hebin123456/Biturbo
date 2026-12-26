"""Measure bt_get_commits through its C ABI on a disposable 50k linear history.

Usage: python3 scripts/benchmark_commits.py LIBRARY [ANOTHER_LIBRARY ...]
Each sample has a new cache handle. The second read reuses just that handle.
"""
import ctypes as ct
from pathlib import Path
from statistics import median
import struct
import subprocess
import sys
import tempfile
from time import perf_counter

ROWS = 50000
PAGE = 10000


class Oid(ct.Structure):
    _fields_ = [("words", ct.c_uint32 * 5)]


class Storage(ct.Structure):
    _fields_ = [
        ("oids", ct.POINTER(Oid)), ("length", ct.c_int64), ("capacity", ct.c_int64),
        ("indexes", ct.POINTER(ct.c_uint32)), ("rows", ct.c_int64),
        ("index_capacity", ct.c_int64), ("more", ct.c_uint8),
    ]


def load(path):
    lib = ct.CDLL(str(Path(path).resolve()))
    lib.bt_new_commit_graph_cache.argtypes = [ct.c_char_p]
    lib.bt_new_commit_graph_cache.restype = ct.c_void_p
    lib.bt_release_commit_graph_cache.argtypes = [ct.POINTER(ct.c_void_p)]
    lib.bt_release_commit_graph_cache.restype = None
    lib.bt_get_commits.argtypes = [
        ct.c_char_p, ct.POINTER(Oid), ct.c_int64, ct.c_uint8,
        ct.c_int64, ct.c_int64, ct.c_int64, ct.POINTER(Oid), ct.c_int64,
        ct.POINTER(ct.c_void_p), ct.c_void_p, ct.POINTER(Storage),
    ]
    lib.bt_release_commit_storage.argtypes = [ct.POINTER(Storage)]
    lib.bt_release_commit_storage.restype = None
    return lib


def populate(repo):
    subprocess.run(["git", "init", "-qb", "main", repo], check=True)
    data = "".join(
        f"commit refs/heads/main\ncommitter Bench <bench@example.com> {1700000000+i} +0000\ndata 8\n{i:08d}\n\n"
        for i in range(ROWS)
    )
    subprocess.run(["git", "fast-import", "--quiet"], input=data.encode(), cwd=repo, check=True)


def get_oid(repo, ref):
    value = subprocess.check_output(["git", "rev-parse", ref], cwd=repo, text=True)
    return Oid((ct.c_uint32 * 5)(*struct.unpack(">5I", bytes.fromhex(value))))


def sample(lib, directory, tips, required, skip, first):
    cache = ct.c_void_p(lib.bt_new_commit_graph_cache(directory))
    times = []
    try:
        for _ in range(2):
            result = Storage()
            start = perf_counter()
            code = lib.bt_get_commits(
                directory, tips, len(tips), 0, PAGE, skip, 1,
                required, len(required), ct.byref(cache), None, ct.byref(result),
            )
            times.append(1000 * (perf_counter() - start))
            try:
                assert code == 0 and result.rows >= PAGE
                assert bytes(result.oids[0]) == bytes(first)
                assert bool(result.more) == (skip * PAGE + result.rows < ROWS)
                count = result.rows
            finally:
                lib.bt_release_commit_storage(ct.byref(result))
    finally:
        lib.bt_release_commit_graph_cache(ct.byref(cache))
    return count, times[0], times[1]


def run(repo, paths):
    directory = str(repo / ".git").encode()
    tip = get_oid(repo, "HEAD")
    other = get_oid(repo, "HEAD~10")
    second = get_oid(repo, f"HEAD~{PAGE}")
    libs = [(path, load(path)) for path in paths]
    for name, roots, required, skip in [
        ("initial-with-HEAD", [tip, tip], [tip], 0),
        ("first-page", [tip], [], 0),
        ("second-page", [tip], [], 1),
        ("duplicate-tip", [tip, tip], [], 1),
        ("two-distinct-tips", [tip, other], [], 1),
    ]:
        tips = (Oid * len(roots))(*roots)
        requested = (Oid * len(required))(*required)
        results = {path: [] for path in paths}
        for iteration in range(6):
            for path, lib in libs[::1 if iteration % 2 == 0 else -1]:
                results[path].append(sample(lib, directory, tips, requested, skip, second if skip else tip))
        for path, samples in results.items():
            count, first_ms, repeat_ms = map(median, zip(*samples[1:]))
            print(f"{name} {path} rows={count} new={first_ms:.3f} ms repeat={repeat_ms:.3f} ms", flush=True)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        populate(root)
        run(root, sys.argv[1:])
