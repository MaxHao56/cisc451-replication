import pandas as pd
import numpy as np


metric_map = {
    "raw_pointer_decls": "Raw Pointer Declarations",
    "raw_pointer_derefs": "Raw Pointer Deferences",
    "unsafe_spans": "Unsafe Lines",
    "unsafe_calls": "Unsafe Call Expressions",
    "unsafe_casts": "Unsafe Type Casts"
}


raw_json = {
    "pwd": {"original": {"unsafe_spans": 704, "unsafe_casts": 704, "unsafe_calls": 217, "raw_pointer_derefs": 85, "raw_pointer_decls": 38}, 
            "translated": {"unsafe_spans": 441, "unsafe_casts": 441, "unsafe_calls": 191, "raw_pointer_derefs": 77, "raw_pointer_decls": 39}},
    "uniq": {"original": {"unsafe_spans": 3027, "unsafe_casts": 3027, "unsafe_calls": 569, "raw_pointer_derefs": 156, "raw_pointer_decls": 85}, 
             "translated": {"unsafe_spans": 1935, "unsafe_casts": 1935, "unsafe_calls": 484, "raw_pointer_derefs": 146, "raw_pointer_decls": 87}},
    "head": {"original": {"unsafe_spans": 3724, "unsafe_casts": 3724, "unsafe_calls": 903, "raw_pointer_derefs": 340, "raw_pointer_decls": 87}, 
             "translated": {"unsafe_spans": 2654, "unsafe_casts": 2654, "unsafe_calls": 729, "raw_pointer_derefs": 300, "raw_pointer_decls": 88}},
    "tail": {"original": {"unsafe_spans": 7203, "unsafe_casts": 7203, "unsafe_calls": 1559, "raw_pointer_derefs": 568, "raw_pointer_decls": 147}, 
             "translated": {"unsafe_spans": 5589, "unsafe_casts": 5589, "unsafe_calls": 1309, "raw_pointer_derefs": 529, "raw_pointer_decls": 146}},
    "split": {"original": {"unsafe_spans": 6836, "unsafe_casts": 6836, "unsafe_calls": 1405, "raw_pointer_derefs": 463, "raw_pointer_decls": 141}, 
              "translated": {"unsafe_spans": 4784, "unsafe_casts": 4784, "unsafe_calls": 1143, "raw_pointer_derefs": 407, "raw_pointer_decls": 139}}
}
# raw_json ={
    # "bzip2": {
    #     "original": {
    #         "unsafe_spans": 12594,
    #         "unsafe_calls": 2580,
    #         "unsafe_casts": 7614,
    #         "raw_pointer_derefs": 3764,
    #         "raw_pointer_decls": 227
    #     },
    #     "translated": {
    #         "unsafe_spans": 10967,
    #         "unsafe_calls": 2422,
    #         "unsafe_casts": 6360,
    #         "raw_pointer_derefs": 3608,
    #         "raw_pointer_decls": 219
    #     }
    # },
    # "genann": {
    #     "original": {
    #         "unsafe_spans": 1634,
    #         "unsafe_calls": 579,
    #         "unsafe_casts": 1319,
    #         "raw_pointer_derefs": 339,
    #         "raw_pointer_decls": 73
    #     },
    #     "translated": {
    #         "unsafe_spans": 1600,
    #         "unsafe_calls": 556,
    #         "unsafe_casts": 760,
    #         "raw_pointer_derefs": 335,
    #         "raw_pointer_decls": 75
    #     }
    # },
    # "grabc": {
    #     "original": {
    #         "unsafe_spans": 214,
    #         "unsafe_calls": 48,
    #         "unsafe_casts": 123,
    #         "raw_pointer_derefs": 21,
    #         "raw_pointer_decls": 13
    #     },
    #     "translated": {
    #         "unsafe_spans": 174,
    #         "unsafe_calls": 48,
    #         "unsafe_casts": 70,
    #         "raw_pointer_derefs": 21,
    #         "raw_pointer_decls": 13
    #     }
    # },
    # "lil": {
    #     "original": {
    #         "unsafe_spans": 4852,
    #         "unsafe_calls": 1809,
    #         "unsafe_casts": 2788,
    #         "raw_pointer_derefs": 1668,
    #         "raw_pointer_decls": 438
    #     },
    #     "translated": {
    #         "unsafe_spans": 4838,
    #         "unsafe_calls": 1870,
    #         "unsafe_casts": 2405,
    #         "raw_pointer_derefs": 1651,
    #         "raw_pointer_decls": 447
    #     }
    # },
    # "optipng": {
    #     "original": {
    #         "unsafe_spans": 82616,
    #         "unsafe_calls": 7854,
    #         "unsafe_casts": 32913,
    #         "raw_pointer_derefs": 6062,
    #         "raw_pointer_decls": 1407
    #     },
    #     "translated": {
    #         "unsafe_spans": 82616,
    #         "unsafe_calls": 7854,
    #         "unsafe_casts": 32913,
    #         "raw_pointer_derefs": 6062,
    #         "raw_pointer_decls": 1407
    #     }
    # },

    # "tulipindicators": {
    #     "original": {
    #         "unsafe_spans": 17671,
    #         "unsafe_calls": 2595,
    #         "unsafe_casts": 12983,
    #         "raw_pointer_derefs": 1847,
    #         "raw_pointer_decls": 866
    #     },
    #     "translated": {
    #         "unsafe_spans": 17346,
    #         "unsafe_calls": 2604,
    #         "unsafe_casts": 11153,
    #         "raw_pointer_derefs": 1709,
    #         "raw_pointer_decls": 798
    #     }
    # },
# }

rows = []
for tool, vals in raw_json.items():
    row = []
    for m_key in metric_map.keys():
        b, a = vals['original'][m_key], vals['translated'][m_key]
        delta = round(((b - a) / b) * 100) if b != 0 else 0
        row.extend([b, a, delta])
    rows.append(row)

cols = pd.MultiIndex.from_tuples([(metric_map[k], sub) for k in metric_map.keys() for sub in ['Before', 'After', 'Δ%']])
df = pd.DataFrame(rows, index=raw_json.keys(), columns=cols)

avg_vals = [df[col].mean() if 'Δ%' in col[1] else np.nan for col in df.columns]
df.loc['avg. Δ%'] = [int(x) if not np.isnan(x) else "" for x in avg_vals]

styled_df = df.style.set_table_styles([
    {'selector': 'th', 'props': [('border', '1px solid black'), ('text-align', 'center'), ('font-weight', 'normal')]},
    {'selector': 'td', 'props': [('border', '1px solid black'), ('text-align', 'center')]},
    {'selector': '.row_heading', 'props': [('border', '1px solid black'), ('text-align', 'left')]}
])

delta_cols = [col for col in df.columns if 'Δ%' in col[1]]
styled_df = styled_df.background_gradient(subset=delta_cols, cmap='Blues', low=0, high=0.5)


styled_df
styled_df.to_html("table.html")