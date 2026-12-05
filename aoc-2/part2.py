# Advent of Code 2026 — Day 2 (Part 2)

from collections import Counter
from itertools import permutations, product
from pathlib import Path

WAYPOINTS = "roygbv"
INPUT_PATH = Path(__file__).with_name("program.txt")
OUTPUT_PATH = Path(__file__).with_name("rearranged_program.txt")

instructions = INPUT_PATH.read_text().rstrip()
counts = Counter(instructions)

unknown_waypoints = set(counts) - set(WAYPOINTS)
if unknown_waypoints:
    raise ValueError(f"Unknown waypoint(s): {''.join(sorted(unknown_waypoints))}")

present = [waypoint for waypoint in WAYPOINTS if counts[waypoint]]
non_root = [waypoint for waypoint in present if waypoint != "r"]
possible_parents = ["r"] + [waypoint for waypoint in present if waypoint != "r"]


def transition_penalty(source, destination):
    return (WAYPOINTS.index(source) - WAYPOINTS.index(destination)) % len(WAYPOINTS)


# Every first visit to a waypoint other than Red must come from an already
# visited waypoint. The cheapest rooted tree gives a lower bound for any order.
minimum_tree_penalty = float("inf")
for parent_choices in product(possible_parents, repeat=len(non_root)):
    parents = dict(zip(non_root, parent_choices))
    if any(parent == waypoint for waypoint, parent in parents.items()):
        continue

    reaches_red = True
    for waypoint in non_root:
        visited = set()
        current = waypoint
        while current != "r":
            if current in visited or current not in parents:
                reaches_red = False
                break
            visited.add(current)
            current = parents[current]
        if not reaches_red:
            break

    if reaches_red:
        tree_penalty = sum(
            transition_penalty(parents[waypoint], waypoint)
            for waypoint in non_root
        )
        minimum_tree_penalty = min(minimum_tree_penalty, tree_penalty)

best_penalty = float("inf")
block_order = ""
for order in permutations(present):
    penalty = 0
    current = "r"
    for waypoint in order:
        penalty += transition_penalty(current, waypoint)
        current = waypoint
    if penalty < best_penalty:
        best_penalty = penalty
        block_order = "".join(order)

if best_penalty != minimum_tree_penalty:
    raise RuntimeError(
        "Could not certify a maximum-distance arrangement using color blocks"
    )

# Keep each color in one block; the selected order reaches the lower bound.
rearranged = "".join(waypoint * counts[waypoint] for waypoint in block_order)
OUTPUT_PATH.write_text(rearranged)

print(f"Wrote {len(rearranged)} instructions to {OUTPUT_PATH.name}")
print(f"Maximum possible distance: {6 * len(rearranged) - best_penalty}")
print(f"Color block order: {block_order}")
