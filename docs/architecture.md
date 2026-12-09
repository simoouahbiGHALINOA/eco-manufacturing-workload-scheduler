# Production-line scheduling architecture

## Input model

Each `WorkCenter` defines an inclusive start boundary and exclusive shift end on a shared minute timeline. Each `ProductionJob` has a positive duration, a due minute, a priority, and a non-empty list of eligible center IDs. All IDs and references are validated before planning, including inactive records.

## Scheduling rules

Active jobs are ordered by earliest due time, highest priority, then lexical job ID. For each job, the scheduler selects the eligible active center with the earliest current availability; equal start times are broken by center ID. A job is assigned only if its checked finish time is at or before that center's shift end. Otherwise it is listed as deferred. Assignments report finish time and `max(finish - due, 0)` lateness.

Centers are independent resources: availability advances only for the selected center. Empty IDs, duplicate IDs, invalid shifts, duplicate or unknown eligibility references, and zero-duration jobs are errors. Time arithmetic is checked to prevent wraparound.

## Boundaries

The scheduler is deterministic and side-effect free. It does not split jobs, model setup/changeover, carry work across shifts, preempt jobs, or access calendars and external systems. Callers must supply consistent time units and reconcile schedules with live production state.
