"""Fetch recordings with a known text from Google's FLEURS test set (CC BY 4.0).

    python3 scripts/speech-clips.py OUT_DIR CLIPS LANGUAGE...     e.g. clips 12 en_us bn_in
"""
import csv, io, pathlib, sys, tarfile, urllib.request

BASE = "https://huggingface.co/datasets/google/fleurs/resolve/main/data"
out, count, languages = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3:]

for language in languages:
    folder = out / language.split("_")[0]
    folder.mkdir(parents=True, exist_ok=True)
    rows = urllib.request.urlopen(f"{BASE}/{language}/test.tsv").read().decode()
    # id, file, text as written, text in lower case without punctuation, ...
    texts = {r[1]: r[3] for r in csv.reader(io.StringIO(rows), delimiter="\t", quoting=csv.QUOTE_NONE)}
    done = 0
    # Read as a stream, to stop long before the end of the archive.
    with tarfile.open(fileobj=urllib.request.urlopen(f"{BASE}/{language}/audio/test.tar.gz"), mode="r|gz") as archive:
        for member in archive:
            name = pathlib.PurePosixPath(member.name).name
            if name not in texts:
                continue
            (folder / name).write_bytes(archive.extractfile(member).read())
            (folder / name).with_suffix(".txt").write_text(texts[name], encoding="utf-8")
            done += 1
            if done == count:
                break
    print(language, done, "clips")
