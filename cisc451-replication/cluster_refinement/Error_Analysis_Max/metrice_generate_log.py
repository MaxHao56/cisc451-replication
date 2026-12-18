import re
from collections import defaultdict  # Corrected spelling
import pandas as pd

def analyze_defid_log(filename):
    with open(filename, "r") as file:  # Added file opening
        lines = file.readlines()

    pass_count = 0
    failure_count = 0
    # attempts_counter = defaultdict(int)  # Corrected spelling
    number_found = []

    for line in lines:
        match = re.search(r'(Success|Failure)', line)  # Fixed missing comma and parentheses
        if match:
            status = match.group(1)  # Use group(1) instead of groups()
            if status == "Success":  # Fixed typo from "Succuss"
                pass_count += 1
            else:
                failure_count += 1
            
            final_number_match = re.search(r'(Success|Failure),\s*(\d+)', line)
            if final_number_match:
                number_found.append(final_number_match.group(2))
            else:
                number_found.append("None")


    series = pd.Series(number_found)
    count_df =series.value_counts().sort_index().rename_axis("Value").reset_index(name="Count")
    # print(count_df)

    total = pass_count + failure_count
    failure_proability = failure_count/total
    summary_df = pd.DataFrame({
        "Result": ["Success", "Failure", "Total", "P(x)"],
        "Count": [int(pass_count), int(failure_count), int(total), failure_proability]
    })

    return summary_df

if __name__ == "__main__":
    log_files = [
        "cat_log", "head_log", "pwd_log", "split_log",
        "tail_log", "truncate_log", "uniq_log"
    ]

    sum_df = []

    for file in log_files:
        df_each = analyze_defid_log(file)
        print(f"\nAnalysis for {file}:\n")
        print(df_each)
        
        sum_df.append(df_each)
    
    combined_df = sum_df[0].copy()
    for df in sum_df:
        combined_df['Count'] += df['Count']
    failure = combined_df.loc[combined_df['Result'] == 'Failure', 'Count'].values[0]
    total = combined_df.loc[combined_df['Result'] == 'Total', 'Count'].values[0]
    p_x = failure / total

    # Update or append the P(x) row
    combined_df.loc[combined_df['Result'] == 'P(x)', 'Count'] = p_x 


    print("\nCombined Summary (Success and Failure only):\n")
    # print(combined_df)