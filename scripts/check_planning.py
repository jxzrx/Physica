#!/usr/bin/env python3
"""Validate the task registry and print tasks whose dependencies are accepted."""

import json
from pathlib import Path, PurePosixPath
import sys


def check(registry):
    required = {
        "id", "title", "agent", "wave", "priority", "status", "depends_on",
        "estimated_complexity", "owned_paths", "deliverables",
        "acceptance_criteria", "verification_commands", "risks",
    }
    allowed_statuses = {
        "backlog", "ready", "in_progress", "blocked", "review", "verified", "completed",
    }
    tasks = registry["tasks"]
    by_id = {}
    for task in tasks:
        missing = required - task.keys()
        if missing:
            raise ValueError(f"{task.get('id', '?')}: missing {sorted(missing)}")
        task_id = task["id"]
        if not isinstance(task_id, str) or not task_id.strip() or task_id in by_id:
            raise ValueError(f"invalid or duplicate task ID: {task_id!r}")
        by_id[task_id] = task
        if task["status"] not in allowed_statuses:
            raise ValueError(f"{task_id}: invalid status")
        if task["priority"] not in {"P0", "P1", "P2", "P3"}:
            raise ValueError(f"{task_id}: invalid priority")
        if not isinstance(task["agent"], str) or not task["agent"].strip():
            raise ValueError(f"{task_id}: one named owner is required")
        if type(task["wave"]) is not int or task["wave"] < 0:
            raise ValueError(f"{task_id}: invalid wave")
        for field in ["owned_paths", "deliverables", "acceptance_criteria", "verification_commands"]:
            values = task[field]
            if not isinstance(values, list) or not values or any(
                not isinstance(value, str) or not value.strip() for value in values
            ):
                raise ValueError(f"{task_id}: {field} must contain nonempty strings")
        if not isinstance(task["depends_on"], list) or any(
            not isinstance(value, str) for value in task["depends_on"]
        ):
            raise ValueError(f"{task_id}: invalid dependencies")
        if len(set(task["depends_on"])) != len(task["depends_on"]):
            raise ValueError(f"{task_id}: repeated dependency")
        for path in task["owned_paths"]:
            parsed = PurePosixPath(path)
            if parsed.is_absolute() or ".." in parsed.parts:
                raise ValueError(f"{task_id}: owned paths must be repository relative")

    visiting, visited = set(), set()

    def visit(task_id, chain):
        if task_id not in by_id:
            raise ValueError(f"unknown dependency: {' -> '.join(chain + [task_id])}")
        if task_id in visiting:
            raise ValueError(f"dependency cycle: {' -> '.join(chain + [task_id])}")
        if task_id in visited:
            return
        visiting.add(task_id)
        for dependency in by_id[task_id]["depends_on"]:
            visit(dependency, chain + [task_id])
        visiting.remove(task_id)
        visited.add(task_id)

    for task_id in by_id:
        visit(task_id, [])

    accepted = {"verified", "completed"}
    ready = [
        task["id"] for task in tasks
        if task["status"] in {"ready", "backlog"}
        and all(by_id[dependency]["status"] in accepted for dependency in task["depends_on"])
    ]
    return len(tasks), ready


def main():
    path = Path(__file__).resolve().parents[1] / ".planning" / "tasks.json"
    try:
        count, ready = check(json.loads(path.read_text()))
    except (OSError, KeyError, TypeError, ValueError) as error:
        print(f"Planning validation failed: {error}", file=sys.stderr)
        return 1
    print(f"Validated {count} unique tasks: required fields, owners and acyclic dependencies.")
    print("Ready dependencies: " + (", ".join(ready) or "none"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
