#!/usr/bin/env python3
# Compare runs A, B, C by percentage of unsafe remaining = 100 * translated/original
# One chart per metric with A/B/C overlaid. Uses matplotlib only, one plot per figure.

import os
import csv
import matplotlib.pyplot as plt

# --------------------------
# Data from your three JSON blocks
# --------------------------

A = {
    "pwd": {"original": {"unsafe_spans": 704, "unsafe_casts": 704, "unsafe_calls": 217, "raw_pointer_derefs": 85, "raw_pointer_decls": 38},
            "translated": {"unsafe_spans": 494, "unsafe_casts": 494, "unsafe_calls": 185, "raw_pointer_derefs": 69, "raw_pointer_decls": 34}},
    "truncate": {"original": {"unsafe_spans": 4050, "unsafe_casts": 4050, "unsafe_calls": 772, "raw_pointer_derefs": 241, "raw_pointer_decls": 68},
                 "translated": {"unsafe_spans": 3238, "unsafe_casts": 3238, "unsafe_calls": 655, "raw_pointer_derefs": 165, "raw_pointer_decls": 65}},
    "uniq": {"original": {"unsafe_spans": 3027, "unsafe_casts": 3027, "unsafe_calls": 569, "raw_pointer_derefs": 156, "raw_pointer_decls": 85},
             "translated": {"unsafe_spans": 2288, "unsafe_casts": 2288, "unsafe_calls": 509, "raw_pointer_derefs": 92, "raw_pointer_decls": 76}},
    "head": {"original": {"unsafe_spans": 3724, "unsafe_casts": 3724, "unsafe_calls": 903, "raw_pointer_derefs": 340, "raw_pointer_decls": 87},
             "translated": {"unsafe_spans": 3398, "unsafe_casts": 3398, "unsafe_calls": 849, "raw_pointer_derefs": 318, "raw_pointer_decls": 80}},
    "cat": {"original": {"unsafe_spans": 3508, "unsafe_casts": 3508, "unsafe_calls": 659, "raw_pointer_derefs": 242, "raw_pointer_decls": 93},
            "translated": {"unsafe_spans": 3174, "unsafe_casts": 3174, "unsafe_calls": 618, "raw_pointer_derefs": 220, "raw_pointer_decls": 65}},
    "tail": {"original": {"unsafe_spans": 7203, "unsafe_casts": 7203, "unsafe_calls": 1559, "raw_pointer_derefs": 568, "raw_pointer_decls": 147},
             "translated": {"unsafe_spans": 6156, "unsafe_casts": 6156, "unsafe_calls": 1473, "raw_pointer_derefs": 493, "raw_pointer_decls": 133}},
    "split": {"original": {"unsafe_spans": 6836, "unsafe_casts": 6836, "unsafe_calls": 1405, "raw_pointer_derefs": 463, "raw_pointer_decls": 141},
              "translated": {"unsafe_spans": 6396, "unsafe_casts": 6396, "unsafe_calls": 1423, "raw_pointer_derefs": 434, "raw_pointer_decls": 137}},
}

B = {
    "pwd": {"original": {"unsafe_spans": 704, "unsafe_casts": 704, "unsafe_calls": 217, "raw_pointer_derefs": 85, "raw_pointer_decls": 38},
            "translated": {"unsafe_spans": 658, "unsafe_casts": 658, "unsafe_calls": 213, "raw_pointer_derefs": 79, "raw_pointer_decls": 32}},
    "truncate": {"original": {"unsafe_spans": 4050, "unsafe_casts": 4050, "unsafe_calls": 772, "raw_pointer_derefs": 241, "raw_pointer_decls": 68},
                 "translated": {"unsafe_spans": 4067, "unsafe_casts": 4067, "unsafe_calls": 779, "raw_pointer_derefs": 236, "raw_pointer_decls": 68}},
    "uniq": {"original": {"unsafe_spans": 3027, "unsafe_casts": 3027, "unsafe_calls": 569, "raw_pointer_derefs": 156, "raw_pointer_decls": 85},
             "translated": {"unsafe_spans": 2975, "unsafe_casts": 2975, "unsafe_calls": 574, "raw_pointer_derefs": 151, "raw_pointer_decls": 79}},
    "head": {"original": {"unsafe_spans": 3724, "unsafe_casts": 3724, "unsafe_calls": 903, "raw_pointer_derefs": 340, "raw_pointer_decls": 87},
             "translated": {"unsafe_spans": 3679, "unsafe_casts": 3679, "unsafe_calls": 891, "raw_pointer_derefs": 334, "raw_pointer_decls": 82}},
    "cat": {"original": {"unsafe_spans": 3508, "unsafe_casts": 3508, "unsafe_calls": 659, "raw_pointer_derefs": 242, "raw_pointer_decls": 93},
            "translated": {"unsafe_spans": 3388, "unsafe_casts": 3388, "unsafe_calls": 651, "raw_pointer_derefs": 239, "raw_pointer_decls": 89}},
    "tail": {"original": {"unsafe_spans": 7203, "unsafe_casts": 7203, "unsafe_calls": 1559, "raw_pointer_derefs": 568, "raw_pointer_decls": 147},
             "translated": {"unsafe_spans": 7021, "unsafe_casts": 7021, "unsafe_calls": 1557, "raw_pointer_derefs": 553, "raw_pointer_decls": 139}},
    "split": {"original": {"unsafe_spans": 6836, "unsafe_casts": 6836, "unsafe_calls": 1405, "raw_pointer_derefs": 463, "raw_pointer_decls": 141},
              "translated": {"unsafe_spans": 6714, "unsafe_casts": 6714, "unsafe_calls": 1416, "raw_pointer_derefs": 458, "raw_pointer_decls": 144}},
}

C = {
    "pwd": {"original": {"unsafe_spans": 704, "unsafe_casts": 704, "unsafe_calls": 217, "raw_pointer_derefs": 85, "raw_pointer_decls": 38},
            "translated": {"unsafe_spans": 663, "unsafe_casts": 663, "unsafe_calls": 235, "raw_pointer_derefs": 80, "raw_pointer_decls": 31}},
    "truncate": {"original": {"unsafe_spans": 4050, "unsafe_casts": 4050, "unsafe_calls": 772, "raw_pointer_derefs": 241, "raw_pointer_decls": 68},
                 "translated": {"unsafe_spans": 3403, "unsafe_casts": 3403, "unsafe_calls": 629, "raw_pointer_derefs": 157, "raw_pointer_decls": 64}},
    "uniq": {"original": {"unsafe_spans": 3027, "unsafe_casts": 3027, "unsafe_calls": 569, "raw_pointer_derefs": 156, "raw_pointer_decls": 85},
             "translated": {"unsafe_spans": 2688, "unsafe_casts": 2688, "unsafe_calls": 573, "raw_pointer_derefs": 148, "raw_pointer_decls": 74}},
    "head": {"original": {"unsafe_spans": 3724, "unsafe_casts": 3724, "unsafe_calls": 903, "raw_pointer_derefs": 340, "raw_pointer_decls": 87},
             "translated": {"unsafe_spans": 3365, "unsafe_casts": 3365, "unsafe_calls": 859, "raw_pointer_derefs": 310, "raw_pointer_decls": 89}},
    "cat": {"original": {"unsafe_spans": 3508, "unsafe_casts": 3508, "unsafe_calls": 659, "raw_pointer_derefs": 242, "raw_pointer_decls": 93},
            "translated": {"unsafe_spans": 3143, "unsafe_casts": 3143, "unsafe_calls": 570, "raw_pointer_derefs": 171, "raw_pointer_decls": 96}},
    "tail": {"original": {"unsafe_spans": 7203, "unsafe_casts": 7203, "unsafe_calls": 1559, "raw_pointer_derefs": 568, "raw_pointer_decls": 147},
             "translated": {"unsafe_spans": 6615, "unsafe_casts": 6615, "unsafe_calls": 1552, "raw_pointer_derefs": 527, "raw_pointer_decls": 152}},
    "split": {"original": {"unsafe_spans": 6836, "unsafe_casts": 6836, "unsafe_calls": 1405, "raw_pointer_derefs": 463, "raw_pointer_decls": 141},
              "translated": {"unsafe_spans": 6170, "unsafe_casts": 6170, "unsafe_calls": 1304, "raw_pointer_derefs": 396, "raw_pointer_decls": 139}},
}

runs = {"cluster": A, "none-repair": B, "c2saferrust": C}
metrics = ["unsafe_spans", "unsafe_casts", "unsafe_calls", "raw_pointer_derefs", "raw_pointer_decls"]
tool_order = ["pwd", "truncate", "uniq", "head", "cat", "tail", "split"]

# --------------------------
# Compute percentages
# --------------------------
def compute_pct(run_data: dict, metric: str):
    """Return (tools, percentages) where percentages[i] = 100 * translated/original for each tool."""
    tools = [t for t in tool_order if t in run_data]
    pct = []
    for t in tools:
        o = run_data[t]["original"][metric]
        tr = run_data[t]["translated"][metric]
        pct.append(100.0 * tr / o if o != 0 else float('nan'))
    return tools, pct

# --------------------------
# Plotting
# --------------------------
def plot_metric(metric: str, outdir: str):
    plt.figure()
    tools = None
    for run_name, data in runs.items():
        tools, pct = compute_pct(data, metric)
        plt.plot(tools, pct, marker="o", label=run_name)
    plt.axhline(100, linestyle="--", linewidth=1)  # 100% = no change (lower is better)
    plt.title(f"{metric.replace('_',' ').title()} — % of Original (Translated / Original * 100)")
    plt.xlabel("Utility")
    plt.ylabel("% of Original")
    plt.legend()
    plt.grid(True, linestyle="--", linewidth=0.5)
    plt.tight_layout()
    os.makedirs(outdir, exist_ok=True)
    plt.savefig(os.path.join(outdir, f"{metric}_pct.png"), dpi=150)

# --------------------------
# Generate all charts + CSV summary
# --------------------------
outdir = "unsafe_pct_charts"
for m in metrics:
    plot_metric(m, outdir)

# CSV with per-utility percentages, plus per-run averages per metric
csv_path = os.path.join(outdir, "unsafe_pct_summary.csv")
os.makedirs(outdir, exist_ok=True)

with open(csv_path, "w", newline="") as f:
    writer = csv.writer(f)
    header = ["metric", "utility"] + list(runs.keys())
    writer.writerow(header)

    # Per-utility rows
    for m in metrics:
        # gather by run
        by_run = {}
        for run_name, data in runs.items():
            tools, pct = compute_pct(data, m)
            by_run[run_name] = dict(zip(tools, pct))
        for t in tools:
            row = [m, t] + [round(by_run[r][t], 2) for r in runs.keys()]
            writer.writerow(row)

    # Blank row
    writer.writerow([])

    # Averages across utilities per run per metric
    writer.writerow(["metric", "AVERAGE_%_Run_cluster", "AVERAGE_%_Run_none-repair", "AVERAGE_%_Run_c2saferrust"])
    for m in metrics:
        avgs = []
        for run_name, data in runs.items():
            _, pct = compute_pct(data, m)
            avgs.append(sum(pct) / len(pct))
        writer.writerow([m] + [round(x, 2) for x in avgs])

print(f"Saved charts to: {os.path.abspath(outdir)}")
print(f"Summary CSV:     {os.path.abspath(csv_path)}")
# Optional: show in interactive sessions
# import matplotlib.pyplot as plt; plt.show()
