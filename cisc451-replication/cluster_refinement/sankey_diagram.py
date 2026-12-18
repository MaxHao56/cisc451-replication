
import os
import plotly.graph_objects as go

# root_path = '/home/jovyan/c2saferrust_referenced_from/coreutils/src/pwd/rust_WIP/_artifacts'
# root_path =  '/home/jovyan/c2saferrust_referenced_from/coreutils/src/cat/rust_WIP/_artifacts'
# root_path = '/home/jovyan/c2saferrust_referenced_from/coreutils/src/head/rust_WIP/_artifacts'
# root_path = '/home/jovyan/c2saferrust_referenced_from/coreutils/src/split/rust_WIP/_artifacts'
# root_path = '/home/jovyan/c2saferrust_referenced_from/coreutils/src/tail/rust_WIP/_artifacts'




# root_path = '/home/jovyan/c2saferrust_referenced_from/coreutils/src/truncate/rust_WIP/_artifacts'
root_path = '/home/jovyan/c2saferrust_referenced_from/coreutils/src/uniq/rust_WIP/_artifacts'


# Data tracking
nodes = ["All Bundles"]
sources = []
targets = []
values = []
error_categories = {}

# 1. Get all bundles (The 127 units)
bundles = sorted([d for d in os.listdir(root_path) if d.startswith('bundle_')])

for bundle in bundles:
    bundle_path = os.path.join(root_path, bundle)
    if not os.path.isdir(bundle_path):
        continue
        
    # Get all attempts for this specific bundle
    attempts = sorted([d for d in os.listdir(bundle_path) if d.startswith('attempt_')])
    
    # We use a set to ensure we only record a unique outcome ONCE per bundle
    bundle_outcomes = set()

    for attempt in attempts:
        attempt_path = os.path.join(bundle_path, attempt)
        err_file = os.path.join(attempt_path, 'compile_err.txt')
        
        # Determine Outcome
        if os.path.exists(err_file) and os.path.getsize(err_file) > 0:
            with open(err_file, 'r') as f:
                first_line = f.readline().strip()
                outcome = first_line.split(':')[0] if ':' in first_line else "Other Error"
                bundle_outcomes.add(outcome)
        else:
            bundle_outcomes.add("Success")

    # 2. Record the outcome for the bundle
    # If "Success" is in the set of outcomes, we prioritize recording it as a success
    # Otherwise, we record the unique error(s) found
    final_outcome = "Success" if "Success" in bundle_outcomes else list(bundle_outcomes)[0] if bundle_outcomes else "Unknown"

    # 3. Add to Sankey Data
    if final_outcome not in error_categories:
        error_categories[final_outcome] = len(nodes)
        nodes.append(final_outcome)
            
    sources.append(0) # From "All Bundles" node
    targets.append(error_categories[final_outcome])
    values.append(1) # Record exactly ONCE per bundle

# 4. Create the Plot
fig = go.Figure(data=[go.Sankey(
    node = dict(pad=15, thickness=20, label=nodes, color="mediumseagreen"),
    link = dict(source=sources, target=targets, value=values)
)])

fig.update_layout(title_text="Unique Outcomes per Bundle (Deduplicated)", font_size=12)
fig.show()