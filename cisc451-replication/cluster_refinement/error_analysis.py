import re
from collections import Counter
import matplotlib.pyplot as plt

with open("compile_errors_attp_5.txt", "r", encoding="utf-8") as f:
    rustc_output = f.read()

# More tolerant regex
error_matches = re.findall(r'error\[(E\d+)\][\]:]?\s*([^\n]+)', rustc_output)

print(f"Found {len(error_matches)} error matches.")  # Debugging

categories = [f"{code}: {' '.join(msg.split()[:2])}" for code, msg in error_matches]
category_counts = Counter(categories)

if category_counts:
    plt.figure(figsize=(14, 7))
    plt.bar(category_counts.keys(), category_counts.values())
    plt.xticks(rotation=75, ha='right')
    plt.title("Rust Compiler Error Categories (by Code + First Two Words)")
    plt.xlabel("Error Category")
    plt.ylabel("Frequency")
    plt.tight_layout()
    plt.savefig("error_categories5.png")  # Save instead of show
    print("Plot saved as error_categories5.png")
else:
    print("No error categories found.")
