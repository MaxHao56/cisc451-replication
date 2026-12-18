import re
from models import get_model_from_name, ModelException
import os
from pathlib import Path
import subprocess
import shutil
import argparse
import json
import networkx as nx
import random
import matplotlib.pyplot as plt

def prRed(skk): print("\033[91m {}\033[00m" .format(skk))
def prGreen(skk): print("\033[92m {}\033[00m" .format(skk))
def prCyan(skk): print("\033[96m {}\033[00m" .format(skk))
def prYellow(skk): print("\033[93m {}\033[00m" .format(skk))
def prLightPurple(skk): print("\033[94m {}\033[00m" .format(skk))
def prLightGray(skk): print("\033[97m {}\033[00m" .format(skk))


### ////////////////This provides with full span of the translated file //////////////////
def run_slicer(code_dir, ofile_name, max_lines=100000):
    prCyan("Running slicer")
    cmd = f'cd "{code_dir}" && RUSTFLAGS="-Awarnings" cargo slicer -- -Zoutput-file={ofile_name} -Zmax-lines={max_lines}'
    rc = os.system(cmd)
    return os.WEXITSTATUS(rc)

# def run_dataflow(code_dir, ofile_name):

#     prCyan("Running dataflow analysis")
#     cwd = os.getcwd()
#     cmd = 'cd {} && RUSTFLAGS="-Awarnings" cargo slicer -- -Zdataflow-only -Zinput-file={} -Zoutput-file={}'.format(code_dir, ofile_name, ofile_name)
#     status = os.system(cmd)
#     if os.WEXITSTATUS(status) != 0:
#         prRed("Dataflow analysis failed")
#         import pdb; pdb.set_trace()
#     os.chdir(cwd)

# def run_dataflow(code_dir, in_file, out_file):
#     prCyan("Running dataflow analysis")
#     cmd = f'cd "{code_dir}" && RUSTFLAGS="-Awarnings" cargo slicer -- -Zdataflow-only -Zinput-file={in_file} -Zoutput-file={out_file}'
#     rc = os.system(cmd)
#     if os.WEXITSTATUS(rc) != 0:
#         prRed("Dataflow analysis failed")
#         import pdb; pdb.set_trace()
def run_dataflow(code_dir, input_file, output_file):
    prCyan("Running dataflow analysis")
    cmd = (
        f'cd "{code_dir}" && RUSTFLAGS="-Awarnings" cargo slicer -- '
        f'-Zdataflow-only -Zinput-file={input_file} -Zoutput-file={output_file}'
    )
    status = os.system(cmd)
    return os.WEXITSTATUS(status)


def extract_c_body(func, c_code_dir):
    fpath = Path(os.path.join(c_code_dir, func['filename']))
    start_line = func['startLine']
    start_col = func['startCol']
    end_line = func['endLine']
    end_col = func['endCol']

    with open(fpath, 'r') as f:
        lines = f.readlines()
    
    body = lines[start_line-1][start_col-1:]
    for i in range(start_line, end_line-1):
        body += lines[i]
    body += lines[end_line-1][:end_col]
    return body

def select_relevant_upstreams(node, graph, k=2):
    """
    Select the k most relevant upstream functions for context.
    Uses PageRank centrality as the scoring method (famous + principled).
    Prioritizes direct predecessors (callers), but will backfill with successors if needed.
    """
    pagerank_scores = nx.pagerank(graph, alpha=0.85)

    preds = list(graph.predecessors(node))

    succs = list(graph.successors(node))

    ranked_preds = sorted(preds, key=lambda n: pagerank_scores.get(n, 0.0), reverse=True)

    ranked_succs = sorted(succs, key=lambda n: pagerank_scores.get(n, 0.0), reverse=True)


    selected = ranked_preds[:k]
    if len(selected) < k:
        selected += ranked_succs[: (k - len(selected))]

    return selected


def parse_span(span):

    span_parts = span.split(':')
    file_name = span_parts[0]
    start_line = int(span_parts[1])
    start_col = int(span_parts[2])
    end_line = int(span_parts[3].strip())
    end_col = int(span_parts[4].split()[0])

    if len(span.split(':')[4].split()) > 1:
        appendage = span.split(':')[4].split()[1]
    else:
        appendage = ''

    return {'file_name': file_name,
            'start_line': start_line,
            'start_col': start_col,
            'end_line': end_line,
            'end_col': end_col,
            'appendage': appendage}


def span_to_text(code_dir, span, old=False):
    span = parse_span(span)
    fpath = Path(code_dir, span['file_name'])
    if old:
        fpath = fpath.with_suffix('.old')

    if not fpath.exists():
        prRed(f"Missing file for span: {fpath}")
        return ""

    with open(fpath, "r") as f:
        lines = f.readlines()
    n_lines = len(lines)
    if n_lines == 0:
        return ""

    start_line = min(max(1, span['start_line']), n_lines)
    end_line = min(max(1, span['end_line']), n_lines)
    start_col = max(1, span['start_col'])
    end_col = max(1, span['end_col'])

    if start_line == end_line:
        return lines[start_line - 1][start_col - 1:min(end_col, len(lines[start_line - 1]))]
    else:
        return (
            lines[start_line - 1][start_col - 1:] +
            "".join(lines[start_line:end_line - 1]) +
            lines[end_line - 1][:min(end_col, len(lines[end_line - 1]))]
        )

def _span_to_abs(text: str, start_line: int, start_col: int, end_line: int, end_col: int):
    lines = text.splitlines(True)  # keep '\n'
    n = len(lines)
    if not (1 <= start_line <= n and 1 <= end_line <= n):
        raise ValueError(f"Span lines out of range: {start_line}-{end_line} (file has {n})")
    # clamp cols to line length+1 (col is 1-indexed)
    sl = lines[start_line - 1]
    el = lines[end_line - 1]
    start_col = max(1, min(start_col, len(sl) + 1))
    end_col   = max(1, min(end_col,   len(el) + 1))

    # build prefix sums
    offsets = [0]
    for ln in lines:
        offsets.append(offsets[-1] + len(ln))
    abs_start = offsets[start_line - 1] + (start_col - 1)
    abs_end   = offsets[end_line - 1] + (end_col - 1)
    if abs_end < abs_start:
        raise ValueError("Span end before start")
    return abs_start, abs_end


def spans_valid(code_dir, spans):
    for sp in spans:
        s = parse_span(sp)
        p = Path(code_dir, s["file_name"])
        if not p.exists():
            return False
        n = len(p.read_text().splitlines(True))
        if not (1 <= s["start_line"] <= n and 1 <= s["end_line"] <= n):
            return False
    return True

def _linecol_to_abs(lines, line, col):
    if line < 1 or line > len(lines): raise ValueError
    # clamp col to line length+1
    c = max(1, min(col, len(lines[line-1]) + 1))
    return sum(len(lines[i]) for i in range(line-1)) + (c-1)

def replace(code_dir, spans, replacements, imports):
    per_file = {}
    for sp, rep in zip(spans, replacements):
        s = parse_span(sp)
        per_file.setdefault(s["file_name"], []).append((s, rep))

    for file_name, items in per_file.items():
        original = Path(code_dir, file_name)
        backup = original.with_suffix(".old")
        if not backup.exists():
            shutil.copyfile(original, backup)

        text = original.read_text()
        lines = text.splitlines(True)  # keep newlines

        edits = []
        for s, rep in items:
            a = _linecol_to_abs(lines, s["start_line"], s["start_col"])
            b = _linecol_to_abs(lines, s["end_line"], s["end_col"])
            edits.append((a, b, rep))

        # apply from back to front so offsets don’t shift
        edits.sort(key=lambda x: x[0], reverse=True)
        for a, b, rep in edits:
            text = text[:a] + rep + text[b:]

        original.write_text(text)


class CompileException(Exception):
    pass

class RunException(Exception):
    pass

def compile(code_dir, verbose=False):
    cwd = os.getcwd()
    cmd = 'cd {} && RUSTFLAGS="-Awarnings" cargo build'.format(code_dir)

    try:
        result = subprocess.run(
                    cmd,
                    shell=True,
                    timeout=20,
                    stderr=subprocess.STDOUT if verbose else subprocess.PIPE,
                    stdout=None if verbose else subprocess.PIPE,
                )
        if result.returncode != 0:
            compiler_output = result.stderr.decode('utf-8', errors='ignore')
            raise CompileException(compiler_output)

    except (subprocess.TimeoutExpired, TimeoutError):
        raise CompileException("Timeout")

    finally:
        os.chdir(cwd)

def cleanup(code_dir):
    cwd = os.getcwd()
    os.chdir(code_dir)
    cmd = 'rm -rf target'
    try:
        run(cmd)
    except RuntimeError as e:

        for line in str(e).split('\n'):
            if 'cannot remove' in line and "Device or resource busy" in line:
                filename = line.split('\'')[1]
                try:
                    run(f'fuser -k {filename}')
                except:
                    pass
                try:
                    run(f'rm -rf {filename}')
                except:
                    pass
        try:
            run(cmd)
        except RuntimeError as e:
            prRed(f"Failed to fully cleanup {code_dir}")
    os.chdir(cwd)

def select_tests(code_dir, test_dir):
    test_list = []
    if test_dir == "":
        return test_list
    
    binary_path = os.path.join(code_dir, f'target/debug')

    for test_name in os.listdir(test_dir):
        if not test_name.endswith('.sh'):
            continue
        cmd = f'{os.path.join(test_dir, test_name)} {binary_path}'
        try:
            run(cmd)
            prGreen(f"Test {test_name} passed")
            test_list.append(test_name)
        except RuntimeError as e:
            prRed(f"Test {test_name} failed")    
    return test_list

def run(command):

    try:
        result = subprocess.run(
            command,
            shell=True,
            timeout=25,
            stderr=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        if result.returncode != 0:
            exec_output = result.stderr.decode('utf-8', errors='ignore')
            if exec_output.strip() == '':
                exec_output = result.stdout.decode('utf-8', errors='ignore')
            raise RuntimeError(exec_output)
    except subprocess.TimeoutExpired:
        raise RuntimeError("Timeout")


# //////////////// I have made so that callsites are appearing in the file so odnt have worry about for now//////////////
def construct_prompt_for_func(func):

    if len(func['calls']) > 0:
        call_sites = "Here are its call sites\n" + '\n'.join([
f'''Call site {i+1}:
```rust
{call['source']}
```''' for i, call in enumerate(func['calls']) if call['caller'] != func['func_defid']])
        call_site_instruction = ("If the function signature changed in translation, its callsites will need to be modified as well. "
                                 "Place each callsite translation (in the same order it appears above) between <CALL> and </CALL>. "
                                 "Note that even if the callsite is only a single statement, the translation can be mutiple statements. "
                                 "For example, you may need to declare new variables, or convert between types, either before or after the call. "
                                 "The translation should be such that the surrounding code is not affected by the changes.")
    else:
        call_sites = ""
        call_site_instruction = ""
    
    if len(func['imports']) > 0:
        imports = "The file contains the following imports:\n" + '\n'.join([
f'''```rust
{import_['source']}
```''' for import_ in func['imports']])
    else:
        imports = ""
    
    if len(func['globals']) > 0:
        globals = "The function uses the following global variables:\n" + '\n'.join([
f'''```rust
{global_['source']}
```''' for global_ in func['globals']])
    else:
        globals = ""

    chunk_instruction = ""

    prompt = f'''Here is a function:
```rust
{func['source']}
```

{globals}
{imports}
Convert the function to idiomatic Rust, meaning Rust code that does not make use of features like unsafe, raw pointers, and the C API whenever possible. Do not change the function name.

Follow the following format for your output: Place the function translation between the tags <FUNC> and </FUNC>. {call_site_instruction}

{chunk_instruction}
Any functions or variables without definitions are defined elsewhere in the code. Do not attempt to redefine them or import them.
If you are using any new functions and you need new imports for those, place them between the tags <IMPORTS> and </IMPORTS>. This should be only *new* imports. Do not include existing imports.
DO NOT include markdown characters like "```" or "```rust" in your translation.
'''

    return prompt


def preprocess_func(func):
    """
    Only remove recursive call entries.
    """
    func['calls'] = [
        call for call in func.get('calls', [])
        if call['caller'] != func['func_defid']
    ]
    return func

# def modify_span(span_text, *_):
#     return span_text
def modify_span(span_text, old_spans, replacements):
    span = parse_span(span_text)
    old = [parse_span(s) for s in old_spans]

    delta_lines = []
    for o, repl in zip(old, replacements):
        old_len = o["end_line"] - o["start_line"] + 1
        new_len = repl.count("\n") + 1
        delta_lines.append(new_len - old_len)

    total = 0
    for o, d in zip(old, delta_lines):
        if o["file_name"] != span["file_name"]:
            continue
        # ONLY shift spans that start strictly after the replaced region
        if span["start_line"] > o["end_line"]:
            total += d

    if total == 0:
        return span_text

    return f"{span['file_name']}:{span['start_line']+total}:{span['start_col']}: {span['end_line']+total}:{span['end_col']} {span['appendage']}"


def write_graphviz_pdf(G, code_dir, name):
    """
    Write a DOT file and render it to PDF with Graphviz `dot`.
    """
    # Bail if graph is empty
    if G.number_of_nodes() == 0:
        prYellow(f"{name}: graph is empty; skipping")
        return

    # Graphviz/DOT doesn’t like colons in node ids
    safe = nx.relabel_nodes(G, lambda n: str(n).replace(":", "_"))

    dot_path = Path(code_dir, f"{name}.dot")
    pdf_path = Path(code_dir, f"{name}.pdf")

    # Always emit a Graph/DiGraph correctly to DOT
    try:
        if G.is_directed():
            nx.drawing.nx_pydot.write_dot(safe, dot_path)
        else:
            nx.drawing.nx_pydot.write_dot(nx.Graph(safe), dot_path)
    except Exception as e:
        prRed(f"Failed to write DOT for {name}: {e}")
        return

    try:
        # nicer layout: splines & no overlap; quote paths for safety
        run(f'dot -Gsplines=true -Goverlap=false -Tpdf "{dot_path}" -o "{pdf_path}"')
        prGreen(f"Wrote {pdf_path}")
    except Exception as e:
        prRed(f'Warning - failed to generate {pdf_path.name}: {e}')


def replace_translation_unit(code_dir, bundle, functions, func_trans_list, imports):
    # 0) Must match: 1 translation per defid in bundle
    if len(func_trans_list) != len(bundle):
        prYellow(f"Got {len(func_trans_list)} funcs, expected {len(bundle)}; retrying")
        return None, None, functions  

    # 1) Validate spans from CURRENT functions list
    spans = []
    for defid in bundle:
        func = next((f for f in functions if f["func_defid"] == defid), None)
        if func is None:
            prRed(f"Missing defid in functions: {defid}")
            return None, None, functions
        spans.append(func["span"])

    # 2) If spans are stale, try refresh ONCE, and abort if slicer failed
    if not spans_valid(code_dir, spans):
        prYellow("Stale spans detected -> re-running slicer and reloading functions")
        status = run_slicer(code_dir, "slices.json")  # make run_slicer return status
        if status != 0:
            prRed("run_slicer failed; NOT replacing (to avoid corrupting files)")
            return None, None, functions

        functions = json.loads(Path(code_dir, "slices.json").read_text())


        # re-collect spans after refresh
        spans = []
        for defid in bundle:
            func = next((f for f in functions if f["func_defid"] == defid), None)
            if func is None:
                prRed(f"Missing defid after slicer refresh: {defid}")
                return None, None, functions
            spans.append(func["span"])

        if not spans_valid(code_dir, spans):
            prRed("Spans still invalid after slicer refresh; aborting replacement")
            return None, None, functions

    # 3) ONE atomic replace for the whole translation unit
    replace(code_dir, spans, func_trans_list, imports)

    return spans, func_trans_list, functions


if __name__ == '__main__':


    parser = argparse.ArgumentParser(description='Translate code snippets to idiomatic Rust')
    parser.add_argument('--code_dir', type=str, required=True, help='Root directory of the code to translate')
    parser.add_argument('--test_dir', type=str, default="", help='Directory containing tests')
    parser.add_argument('--randomize', action='store_true', help='Randomize the order of functions to translate')
    parser.add_argument('--no_chunking', action='store_true', help='Do not chunk the functions into smaller pieces')
    args = parser.parse_args()

    code_dir = args.code_dir.rstrip('/')
    prCyan("Translating code in directory: {}".format(code_dir))
    compile(code_dir)
    selected_tests = select_tests(code_dir, args.test_dir)
    prCyan("Selected tests: {}".format(selected_tests))
    prCyan("Creating a WIP directory which is a copy of the original")

    new_dirname = code_dir + '_WIP'

    #//////////////// For now I don't think we will need the non-chunked and randomlized translations file//////////////////////

    shutil.copytree(code_dir, new_dirname)
    code_dir = new_dirname
    prCyan("Now working in {}".format(code_dir))

    model = get_model_from_name('gemini')


    ###   Slicer Intializaiton checks (Debugging)  ###
    rc = run_slicer(code_dir, "slices.json")
    if rc != 0:
        raise RuntimeError("initial slicer failed")

    ### Output = Dictionaries[func_defid, span, source, calls, globals, imports...] ###    
    functions = json.loads(Path(code_dir, "slices.json").read_text())


    call_graph = nx.DiGraph()
    for func in functions:
        call_graph.add_node(func['func_defid'])
        for call in func['calls']:
            call_graph.add_edge(call['caller'], func['func_defid'])

    undirected_call_graph = call_graph.to_undirected()

    clusters = list(nx.connected_components(undirected_call_graph))
    desired_clusters = 1

    prCyan(f"Initial clusters from undirected graph: {len(clusters)}")
    with open(Path(code_dir, 'undirected_clusters.txt'), 'w') as f:
        for idx, cluster in enumerate(clusters):
            f.write(f"Cluster {idx}:\n")
            for node in cluster:
                f.write(f"  {node}\n")
            f.write("\n")

    # If too few clusters, supplement with directed SCCs
    if len(clusters) < desired_clusters:
        prYellow("Not enough clusters from undirected graph, adding SCCs from directed graph")
        sccs = list(nx.strongly_connected_components(call_graph))
        while len(clusters) < desired_clusters and sccs:
            clusters.append(sccs.pop())


    scc_ordering = []
    for cluster in clusters:
        subgraph = call_graph.subgraph(cluster)
        try:
            order = list(nx.topological_sort(subgraph))
        except nx.NetworkXUnfeasible:
            order = list(nx.dfs_postorder_nodes(subgraph))
        scc_ordering.append(order)

    with open(Path(code_dir, 'translation_units.txt'), 'w') as f:
        for idx, group in enumerate(scc_ordering):
            f.write(f"Cluster {idx}:\n")
            for node in group:
                f.write(f"  {node}\n")
            f.write("\n")
  
    write_graphviz_pdf(call_graph, code_dir, 'callgraph_directed')
    write_graphviz_pdf(undirected_call_graph, code_dir, 'callgraph_undirected')


    func_ordering = []
    for component in nx.weakly_connected_components(call_graph):
        subgraph = call_graph.subgraph(component)
        try:
            func_ordering += list(reversed(list(nx.topological_sort(subgraph))))
        except nx.NetworkXUnfeasible:
            func_ordering += list(nx.dfs_postorder_nodes(subgraph))

    func_ordering = [f for f in func_ordering]

    if args.randomize:
        random.shuffle(func_ordering)

    with open(Path(code_dir, 'ordering.txt'), 'w') as f:
        f.write('\n'.join(func_ordering))


    defid_to_cluster = {}
    for i, group in enumerate(scc_ordering):
        for node in group:
            defid_to_cluster[node] = i


    cluster_info_path = Path(code_dir, 'cluster_Info.txt')
    with open(cluster_info_path, 'w') as f:
        f.write("# cluster_Info.txt\n")
        f.write("# Each line: Iteration, Target(defid,cluster), Upstreams[(defid,cluster)...], IncludedClusters{...}\n\n")



    pair_list = []

    # This is for function ordering picking up and also choosing how many function are in one translated cluster

    for defid in func_ordering:
        # Pick the target function
        func = [f for f in functions if f['func_defid'] == defid][0]

        # Pick up to 2 most relevant upstreams
        upstream_ids = select_relevant_upstreams(defid, call_graph, k=2)
        upstream_ids = [uid for uid in upstream_ids if uid is not None][:2]


        bundle = [defid] + upstream_ids

        pair_list.append((bundle, 'root'))


    log_file = Path(code_dir, 'log.txt')
    prompt_file = Path(code_dir, 'prompts.txt')

    responses_dir = Path(code_dir, 'responses')
    responses_dir.mkdir(exist_ok=True)

    for iter_idx, (bundle, _) in enumerate(pair_list, start=1):
        target_defid = bundle[0]
        upstream_ids = bundle[1:]

        #  clusters for target  and upstreams
        target_cluster = defid_to_cluster.get(target_defid, None)
        upstream_clusters = [defid_to_cluster.get(uid, None) for uid in upstream_ids]
        included_clusters = sorted(set([c for c in [target_cluster] + upstream_clusters if c is not None]))

        # wrrite cluster_Info.txt (one line per iteration)
        with open(cluster_info_path, 'a') as cf:
            cf.write(
                f"Iter {iter_idx}: "
                f"Target=({target_defid},{target_cluster}), "
                f"Upstreams={[ (uid, c) for uid, c in zip(upstream_ids, upstream_clusters) ]}, "
                f"IncludedClusters={{{{ {', '.join(map(str, included_clusters))} }}}}\n"
            )

        # Reload slices.json so spans are sure its the right index or the positiosn 
        functions = json.loads(Path(code_dir, 'slices.json').read_text())

        # Getding  target  and upstream fn
        target_func = preprocess_func([f for f in functions if f['func_defid'] == target_defid][0])
        upstreams = []
        for uid in upstream_ids:
            cand = [f for f in functions if f['func_defid'] == uid]
            if cand:
                upstreams.append(preprocess_func(cand[0]))

        def construct_prompt_with_upstreams(target_func, upstream_funcs):
            """
            Construct a complete multi-function translation prompt.
            Each function section includes:
            - Source code
            - Imports
            The general translation instructions (Any functions or variables...) appear only once at the end.
            """
            prompt = "Here are related functions from the codebase:\n\n"
            all_funcs = [target_func] + upstream_funcs


            for i, func in enumerate(all_funcs, start=1):
                # Extract liveness info
                # live_in = 'None '
                # live_out = 'None'

                # Extract globals
                if func.get('globals'):
                    globals_text = "The function uses the following global variables:\n" + "\n".join(
                        [f"```rust\n{g['source']}\n```" for g in func['globals']]
                    )
                else:
                    globals_text = "The function does not use any global variables."

                # Extract imports
                if func.get('imports'):
                    imports_text = "The file contains the following imports:\n" + "\n".join(
                        [f"```rust\n{imp['source']}\n```" for imp in func['imports']]
                    )
                else:
                    imports_text = "No explicit imports are shown for this function."

                # Build per-function section
                prompt += (
                    f"<FUNC {i}>:\n{func['source']}\n</FUNC {i}>\n\n"
                )

            # Add unified end instructions only once
            prompt += (
                "Convert ALL of the above functions to idiomatic Rust, in the same order.\n"
                "Each translation MUST be placed between the corresponding <FUNC i>...</FUNC i>.\n"
                "DO NOT include markdown code fences like ```rust.\n\n"
                "Any functions or variables without definitions are defined elsewhere in the code. "
                "Do not attempt to redefine them or import them.\n"
                "Do NOT add or modify any imports in the file. Assume required imports already exist.\n"
            )


            return prompt

        # This to control how many functions are being passed to the prompts for now lets make it 1 so for scable purposes and testing pruposes
        prompt = construct_prompt_with_upstreams(target_func, upstreams)


        prCyan(f"Translating bundle: target {target_defid} + {len(upstreams)} upstream(s)")
        prLightGray(prompt)

        
        with open(prompt_file, 'a', encoding='utf-8') as f:

            f.write(prompt)
            f.write("\n" + "-" * 80 + "\n")

        conversation = [
            {'role': 'system', 'content': 'You are an intelligent code assistant'},
            {'role': 'user', 'content': prompt.strip()},
        ]
        conversation_start = conversation.copy()

        all_spans = []
        all_replacements = []

        MAX_ATTEMPTS = 5
        success = False

        for attempt in range(MAX_ATTEMPTS):
            prCyan(f"Attempt {attempt+1} of {MAX_ATTEMPTS}")

            try:
                response = model.gen(conversation)[0]
            except ModelException as e:
                prRed(f"Model exception: {e}. Retrying...")
                continue

            # --- Save raw response for inspection ---
            safe_target = str(target_defid).replace(":", "_").replace("/", "_")
            resp_path = responses_dir / f"iter_{iter_idx:04d}_attempt_{attempt+1}_target_{safe_target}.txt"
            with open(resp_path, "w", encoding="utf-8") as rf:
                rf.write(f"# Iter {iter_idx}, Attempt {attempt+1}\n")
                rf.write(f"# Target: {target_defid}\n")
                rf.write(f"# Upstreams: {upstream_ids}\n\n")
                rf.write(response)

            prCyan("Generated translations:")
            print("-" * 60)
            print(response)
            print("-" * 60)


            imports = ""

            pattern = re.compile(
                r"<\s*FUNC\s*(\d+)\s*>\s*(.*?)\s*</\s*FUNC\s*\1\s*>",
                flags=re.DOTALL
            )

            func_trans_list = []
            for m in pattern.finditer(response):
                func_id = m.group(1)
                func_text = m.group(2).strip()
                func_trans_list.append((func_id, func_text))
                
            # func_trans_list = sorted(func_trans_list, key=lambda x: int(x[0]))
            func_trans_list = [text for (_, text) in sorted(func_trans_list, key=lambda x: int(x[0]))]
            # I would rather the program breaks down and I fix it

            prCyan(f"Found {len(func_trans_list)} function(s)")

            # --- Replace all functions in this translation unit ---
            res = replace_translation_unit(code_dir, bundle, functions, func_trans_list, imports)
            if res[0] is None:
                continue
            all_spans, all_replacements, functions = res
            # --- Try compiling the modified code ---
            prCyan("Attempting to compile the new code...")
            try:
                compile(code_dir)
                prGreen("Compilation successful.")
                success = True

            except CompileException as e:
                prRed("Compilation failed.")
                err_log = responses_dir / f"iter_{iter_idx:04d}_attempt_{attempt+1}_target_{safe_target}_compile_error.log"
                with open(err_log, "w", encoding="utf-8") as ef:
                    ef.write(str(e))

                if "Timeout" in str(e):
                    prRed("Timeout encountered, retrying...")
                    continue

                feedback = (
                    "The translation generated the following compile error:\n"
                    f"{e}\n\n"
                    "Please re-generate *all* translated functions "
                    "following the same tag format:\n"
                    "<FUNC n>...</FUNC n>.\n"
                    "DO NOT include Markdown code fences like ``` or ```rust.\n"
                    "Do NOT modify imports; assume they are already correct.\n"
                )

                prLightGray(feedback)
                conversation += [
                    {'role': 'assistant', 'content': response},
                    {'role': 'user', 'content': feedback.strip()},
                ]
                continue


            if success:
                # 1) regenerate slices.json from the real code (NO modify_span)
                rc = run_slicer(code_dir, "slices.json")
                if rc != 0:
                    prRed("slicer failed after successful compile; rolling back")
                    success = False
                    continue  # IMPORTANT: don’t keep going

                # 2) run dataflow ONCE, to a new file
                rc = run_dataflow(code_dir, "slices.json", "slices_df.json")
                if rc != 0:
                    prRed("dataflow failed after successful compile; rolling back")
                    success = False
                    continue

                # 3) if you want slices.json to always be the dataflow version:
                shutil.move(str(Path(code_dir, "slices_df.json")), str(Path(code_dir, "slices.json")))

                # cleanup backups only after everything is good
                for file in Path(code_dir).rglob("*.old"):
                    file.unlink()
                cleanup(code_dir)

                break  # MUST be aligned with rc/run_dataflow/etc.

        if not success:
            prRed("Rolling back changes for triad")
            for span in all_spans:
                file = Path(code_dir, span.split(':')[0])
                if file.with_suffix('.old').exists():
                    shutil.copy(file.with_suffix('.old'), file)
                    file.with_suffix('.old').unlink()
            cleanup(code_dir)
            with open(log_file, 'a', encoding='utf-8') as f:
                f.write(f"Triad {bundle}, Failure, {MAX_ATTEMPTS}\n")
