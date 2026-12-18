import json
import pandas as pd
import matplotlib.pyplot as plt

def load_json(path):
    with open(path, "r") as f:
        return json.load(f)

def compare_translated(old_path, new_path, out_csv="translated_vs_translated.csv"):
    old_data = load_json(old_path)
    new_data = load_json(new_path)

    programs = sorted(set(old_data.keys()) | set(new_data.keys()))

    # Collect all possible metrics from translated sections
    metrics = set()
    for p in programs:
        if p in old_data and "translated" in old_data[p]:
            metrics.update(old_data[p]["translated"].keys())
        if p in new_data and "translated" in new_data[p]:
            metrics.update(new_data[p]["translated"].keys())
    metrics = sorted(metrics)

    rows = []
    for p in programs:
        old_trans = old_data.get(p, {}).get("translated", {})
        new_trans = new_data.get(p, {}).get("translated", {})

        for m in metrics:
            old_val = old_trans.get(m, None)
            new_val = new_trans.get(m, None)

            if old_val is None or new_val is None:
                continue

            delta = new_val - old_val
            pct_change = (delta / old_val) * 100 if old_val != 0 else float("nan")

            rows.append({
                "program": p,
                "metric": m,
                "translated_old": old_val,
                "translated_new": new_val,
                "delta(new-old)": delta,
                "pct_change": pct_change
            })

    df = pd.DataFrame(rows)
    df.to_csv(out_csv, index=False)
    print(f"Saved comparison table: {out_csv}")

    # --- Summary totals per metric (across all repos) ---
    summary = df.groupby("metric")[["translated_old", "translated_new"]].sum()
    summary["delta(new-old)"] = summary["translated_new"] - summary["translated_old"]
    summary["pct_change"] = (summary["delta(new-old)"] / summary["translated_old"]) * 100
    summary.to_csv("translated_metric_totals.csv")
    print("Saved totals per metric: translated_metric_totals.csv")

    # --- Make one plot per metric (old vs new translated across repos) ---
    # for m in metrics:
    #     sub = df[df["metric"] == m].sort_values("program")
    #     if sub.empty:
    #         continue

    #     plt.figure(figsize=(10, 6))
    #     plt.plot(sub["program"], sub["translated_old"], marker="o", label="orignal_method Translated")
    #     plt.plot(sub["program"], sub["translated_new"], marker="s", linestyle="--", label="New moethod Translated")

    #     plt.title(f"Translated Comparison (Old vs New): {m}")
    #     plt.xlabel("Repo / Program")
    #     plt.ylabel(m)
    #     plt.grid(True, linestyle=":", alpha=0.6)
    #     plt.legend()
    #     plt.tight_layout()

    #     filename = f"translated_old_vs_new_{m}.png"
    #     plt.savefig(filename)
    #     plt.close()
    #     print(f"Saved plot: {filename}")
    import numpy as np

    # --- Make one BAR plot per metric (old vs new translated across repos) ---
    for m in metrics:
        sub = df[df["metric"] == m].sort_values("program")
        if sub.empty:
            continue

        x = np.arange(len(sub["program"]))  # positions
        width = 0.35  # bar width

        plt.figure(figsize=(12, 6))

        plt.bar(x - width/2, sub["translated_old"], width, label="Original Method")
        plt.bar(x + width/2, sub["translated_new"], width, label="New Method")

        plt.xticks(x, sub["program"], rotation=45, ha="right")

        plt.title(f"Translated Comparison (Old vs New): {m}")
        plt.xlabel("Repo / Program")
        plt.ylabel(m)
        plt.grid(axis="y", linestyle=":", alpha=0.6)
        plt.legend()

        plt.tight_layout()

        filename = f"translated_old_vs_new_bar_{m}.png"
        plt.savefig(filename)
        plt.close()
        print(f"Saved bar plot: {filename}")

if __name__ == "__main__":
    # change filenames here
    compare_translated("original.json", "new.json")
