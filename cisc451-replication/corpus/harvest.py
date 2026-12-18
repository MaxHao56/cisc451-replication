"""P1 Harvest: collect every 2019-2026 record whose title (or abstract, where
the source has one) contains the whole word "Rust".

Usage:
  python -m corpus.harvest dblp  --xml dblp.xml.gz        --out data/corpus/p1_dblp.jsonl
  python -m corpus.harvest acm   --bib acm_export.bib     --out data/corpus/p1_acm.jsonl
  python -m corpus.harvest arxiv --out data/corpus/p1_arxiv.jsonl [--sleep 3]

DBLP:  full XML dump from https://dblp.org/xml/ (titles only; DBLP has no
       abstracts). Requires dblp.dtd next to the XML file.
ACM:   BibTeX export of an ACM DL search for "Rust" in title, abstract and
       keywords (the search itself is done in the browser; save the export).
arXiv: queried through the public API, one year at a time, in the
       categories listed in config/arxiv_categories.json.
"""
from __future__ import annotations

import argparse
import gzip
import json
import re
import time
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

from corpus.common import (ROOT, YEAR_MAX, YEAR_MIN, has_rust_word,
                           make_record, write_jsonl, write_log)

DBLP_TYPES = {"article", "inproceedings", "proceedings", "book",
              "incollection", "phdthesis", "mastersthesis", "www"}


# --------------------------------------------------------------------- DBLP
def harvest_dblp(xml_path: Path) -> list[dict]:
    opener = gzip.open if str(xml_path).endswith(".gz") else open
    out, seen = [], 0
    with opener(xml_path, "rb") as f:
        parser = ET.XMLParser()
        # dblp.xml uses character entities (e.g. &ouml;) declared in dblp.dtd;
        # expat resolves undeclared ones through parser.entity.
        parser.entity.update(_dblp_entities(xml_path.parent / "dblp.dtd"))
        for _, elem in ET.iterparse(f, events=("end",), parser=parser):
            if elem.tag not in DBLP_TYPES:
                continue
            seen += 1
            title = "".join(elem.find("title").itertext()) if elem.find("title") is not None else ""
            year_txt = elem.findtext("year")
            year = int(year_txt) if year_txt and year_txt.isdigit() else None
            if year and YEAR_MIN <= year <= YEAR_MAX and has_rust_word(title):
                ees = [e.text or "" for e in elem.findall("ee")]
                doi = next((e for e in ees if "doi.org" in e), None)
                arx = next((e for e in ees if "arxiv.org" in e), None)
                venue = elem.findtext("booktitle") or elem.findtext("journal")
                out.append(make_record("dblp", title, year, venue, None, doi, arx,
                                       [a.text for a in elem.findall("author")],
                                       elem.get("key")))
            elem.clear()
    write_log("p1_dblp", {"records_scanned": seen, "kept": len(out)})
    return out


def _dblp_entities(dtd: Path) -> dict:
    ents = {}
    if dtd.exists():
        for name, code in re.findall(r'<!ENTITY\s+(\w+)\s+"&#(\d+);"', dtd.read_text("latin-1")):
            ents[name] = chr(int(code))
    return ents


# ---------------------------------------------------------------------- ACM
def parse_bibtex(text: str) -> list[dict]:
    """Small BibTeX parser that handles nested braces in field values."""
    entries, i = [], 0
    while True:
        at = text.find("@", i)
        if at < 0:
            break
        brace = text.find("{", at)
        if brace < 0:
            break
        etype = text[at + 1:brace].strip().lower()
        depth, j = 0, brace
        while j < len(text):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        body = text[brace + 1:j]
        i = j + 1
        key, _, rest = body.partition(",")
        fields, k = {}, 0
        while k < len(rest):
            m = re.match(r"\s*([A-Za-z_-]+)\s*=\s*", rest[k:])
            if not m:
                break
            name = m.group(1).lower()
            k += m.end()
            if k < len(rest) and rest[k] == "{":
                depth, start = 0, k
                while k < len(rest):
                    if rest[k] == "{":
                        depth += 1
                    elif rest[k] == "}":
                        depth -= 1
                        if depth == 0:
                            break
                    k += 1
                value = rest[start + 1:k]
                k += 1
            elif k < len(rest) and rest[k] == '"':
                end = rest.find('"', k + 1)
                value, k = rest[k + 1:end], end + 1
            else:
                m2 = re.match(r"[^,]*", rest[k:])
                value, k = m2.group(0).strip(), k + m2.end()
            fields[name] = re.sub(r"[{}]", "", value).strip()
            m3 = re.match(r"\s*,", rest[k:])
            if m3:
                k += m3.end()
        entries.append({"type": etype, "key": key.strip(), **fields})
    return entries


def harvest_acm(bib_path: Path) -> list[dict]:
    entries = parse_bibtex(bib_path.read_text(encoding="utf-8"))
    out = []
    for e in entries:
        year = int(e["year"]) if e.get("year", "").isdigit() else None
        title, abstract = e.get("title", ""), e.get("abstract")
        if year and YEAR_MIN <= year <= YEAR_MAX and has_rust_word(title, abstract, e.get("keywords")):
            venue = e.get("booktitle") or e.get("journal") or e.get("series")
            authors = [a.strip() for a in e.get("author", "").split(" and ") if a.strip()]
            out.append(make_record("acm", title, year, venue, abstract, e.get("doi"),
                                   None, authors, e["key"]))
    write_log("p1_acm", {"entries_in_export": len(entries), "kept": len(out)})
    return out


# -------------------------------------------------------------------- arXiv
ATOM = "{http://www.w3.org/2005/Atom}"
API = "https://export.arxiv.org/api/query"


def harvest_arxiv(sleep: float = 3.0, page: int = 200) -> list[dict]:
    cats = json.loads((ROOT / "config" / "arxiv_categories.json").read_text())
    cat_q = " OR ".join(f"cat:{c}" for c in cats)
    out, per_year = {}, {}
    for year in range(YEAR_MIN, YEAR_MAX + 1):
        q = (f"(ti:Rust OR abs:Rust) AND ({cat_q}) AND "
             f"submittedDate:[{year}01010000 TO {year}12312359]")
        start, n_year = 0, 0
        while True:
            url = API + "?" + urllib.parse.urlencode(
                {"search_query": q, "start": start, "max_results": page,
                 "sortBy": "submittedDate", "sortOrder": "ascending"})
            with urllib.request.urlopen(url, timeout=60) as resp:
                root = ET.fromstring(resp.read())
            entries = root.findall(f"{ATOM}entry")
            for e in entries:
                rec = parse_arxiv_entry(e)
                if rec and has_rust_word(rec["title"], rec["abstract"]):
                    out[rec["arxiv"]] = rec
                    n_year += 1
            if len(entries) < page:
                break
            start += page
            time.sleep(sleep)
        per_year[str(year)] = n_year
        time.sleep(sleep)
    records = list(out.values())
    write_log("p1_arxiv", {"kept": len(records), **{f"year_{y}": n for y, n in per_year.items()}})
    return records


def parse_arxiv_entry(e: ET.Element) -> dict | None:
    ident = e.findtext(f"{ATOM}id") or ""
    published = e.findtext(f"{ATOM}published") or ""
    year = int(published[:4]) if published[:4].isdigit() else None
    title = re.sub(r"\s+", " ", e.findtext(f"{ATOM}title") or "")
    abstract = re.sub(r"\s+", " ", e.findtext(f"{ATOM}summary") or "")
    doi = e.findtext("{http://arxiv.org/schemas/atom}doi")
    jref = e.findtext("{http://arxiv.org/schemas/atom}journal_ref")
    authors = [a.findtext(f"{ATOM}name") for a in e.findall(f"{ATOM}author")]
    if not ident:
        return None
    return make_record("arxiv", title, year, jref or "arXiv", abstract, doi, ident,
                       authors, ident)


# --------------------------------------------------------------------- main
def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("source", choices=["dblp", "acm", "arxiv"])
    ap.add_argument("--xml", type=Path)
    ap.add_argument("--bib", type=Path)
    ap.add_argument("--sleep", type=float, default=3.0)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    if a.source == "dblp":
        recs = harvest_dblp(a.xml)
    elif a.source == "acm":
        recs = harvest_acm(a.bib)
    else:
        recs = harvest_arxiv(a.sleep)
    write_jsonl(a.out, recs)


if __name__ == "__main__":
    main()
