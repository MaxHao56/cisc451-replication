import json
import pandas as pd
import plotly.graph_objects as go
from collections import Counter
import argparse
import os
import sys

# ========== Error Categorization (from "Lost in Translation" paper) ==========

def classify_error_paper(msg: str) -> str:
    """
    Classify error messages into the 5 main categories from
    'Lost in Translation: A Study of Bugs Introduced by LLMs while Translating Code (ICSE 2024)'.
    """

    msg_lower = msg.lower()

    # ---- 1. Syntactic & Semantic Differences ----
    if any(kw in msg_lower for kw in [
        "syntax", "unexpected token", "unclosed", "parse error",
        "expected", "missing", "unreachable", "invalid", "pattern", "return type"
    ]):
        return "🧱 Syntactic & Semantic Differences"

    # ---- 2. Data-Related Bugs (Mismatch Group) ----
    if any(kw in msg_lower for kw in [
        "mismatch", "type", "cast", "convert", "data", "parseint",
        "invalid type", "typeerror", "incompatible"
    ]):
        return "📊 Data-Related Bugs (Mismatch)"

    # ---- 3. Dependency & Logic Bugs ----
    if any(kw in msg_lower for kw in [
        "undefined", "not found", "cannot find", "missing import",
        "module not found", "reference", "logic", "assertion", "panic",
        "index out of bounds", "overflow", "divide by zero"
    ]):
        return "🔗 Dependency & Logic Bugs"

    # ---- 4. Model-Specific Constraints ----
    if any(kw in msg_lower for kw in [
        "context length", "truncation", "token limit", "incomplete",
        "model output", "generation stopped", "context window"
    ]):
        return "🧠 Model-Specific Constraints"

    # ---- 5. Other or Miscellaneous ----
    return "❓ Other or Miscellaneous"


# ========== Sankey Generation ==========

def make_sankey_categories(fail_log):
    if not os.path.exists(fail_log):
        print(f"[ERROR] File not found: {fail_log}")
        sys.exit(1)

    # Load JSONL records
    with open(fail_log, 'r') as f:
        rows = [json.loads(line.strip()) for line in f if line.strip()]

    if not rows:
        print("[WARN] No entries found in the failure log.")
        return

    df = pd.DataFrame(rows)
    df["category"] = df["error_message"].apply(classify_error_paper)

    # Count each category
    counts = df["category"].value_counts().to_dict()

    # Create source and target lists
    labels = ["All Errors"] + list(counts.keys())
    source = [0] * len(counts)  # All flow from root (index 0)
    target = list(range(1, len(counts) + 1))
    value = list(counts.values())

    fig = go.Figure(go.Sankey(
        arrangement="snap",
        node=dict(
            label=labels,
            pad=20,
            thickness=20,
            line=dict(color="black", width=0.4),
            color=["lightcoral"] + ["lightsteelblue"] * len(counts)
        ),
        link=dict(
            source=source,
            target=target,
            value=value,
            color="rgba(100,100,100,0.4)"
        )
    ))

    fig.update_layout(
        title_text="Error Categories (LLM Code Translation Study - Top-Level)",
        font_size=10,
        width=950,
        height=600,
        margin=dict(l=20, r=20, t=40, b=20)
    )

    # Save HTML + PDF (requires kaleido)
    output_html = os.path.splitext(fail_log)[0] + "_categories.html"
    output_pdf = os.path.splitext(fail_log)[0] + "_categories.pdf"

    fig.write_html(output_html)
    try:
        fig.write_image(output_pdf, format="pdf", engine="kaleido")
        print(f"[INFO] Sankey diagram saved as {output_pdf}")
    except Exception as e:
        print(f"[WARN] Could not save as PDF (install kaleido?): {e}\nHTML saved at {output_html}")

    fig.show()


# ========== CLI Entrypoint ==========

def main():
    parser = argparse.ArgumentParser(description="Generate Sankey diagram for high-level error categories")
    parser.add_argument("fail_log", type=str, help="Path to failures.jsonl file")
    args = parser.parse_args()
    make_sankey_categories(args.fail_log)

if __name__ == "__main__":
    main()
