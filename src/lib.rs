use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkCenter {
    pub id: String,
    pub available_from: u64,
    pub shift_ends_at: u64,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionJob {
    pub id: String,
    pub eligible_centers: Vec<String>,
    pub duration: u64,
    pub due_at: u64,
    pub priority: u32,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub job_id: String,
    pub center_id: String,
    pub starts_at: u64,
    pub finishes_at: u64,
    pub minutes_late: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ProductionSchedule {
    pub assignments: Vec<Assignment>,
    pub deferred: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SchedulingError {
    EmptyId,
    DuplicateId,
    InvalidShift,
    ZeroDuration,
    NoEligibleCenter,
    UnknownCenter,
    DuplicateEligibleCenter,
    TimeOverflow,
}

pub fn schedule(
    centers: &[WorkCenter],
    jobs: &[ProductionJob],
) -> Result<ProductionSchedule, SchedulingError> {
    let mut center_index = std::collections::BTreeMap::new();
    for (index, center) in centers.iter().enumerate() {
        if center.id.trim().is_empty() {
            return Err(SchedulingError::EmptyId);
        }
        if center_index.insert(center.id.as_str(), index).is_some() {
            return Err(SchedulingError::DuplicateId);
        }
        if center.available_from > center.shift_ends_at {
            return Err(SchedulingError::InvalidShift);
        }
    }

    let mut seen_jobs = BTreeSet::new();
    for job in jobs {
        if job.id.trim().is_empty() {
            return Err(SchedulingError::EmptyId);
        }
        if !seen_jobs.insert(job.id.as_str()) {
            return Err(SchedulingError::DuplicateId);
        }
        if job.duration == 0 {
            return Err(SchedulingError::ZeroDuration);
        }
        if job.eligible_centers.is_empty() {
            return Err(SchedulingError::NoEligibleCenter);
        }
        let mut eligible = BTreeSet::new();
        for center_id in &job.eligible_centers {
            if center_id.trim().is_empty() {
                return Err(SchedulingError::EmptyId);
            }
            if !eligible.insert(center_id.as_str()) {
                return Err(SchedulingError::DuplicateEligibleCenter);
            }
            if !center_index.contains_key(center_id.as_str()) {
                return Err(SchedulingError::UnknownCenter);
            }
        }
    }

    let mut availability: Vec<u64> = centers.iter().map(|center| center.available_from).collect();
    let mut ordered: Vec<&ProductionJob> = jobs.iter().filter(|job| job.active).collect();
    ordered.sort_by(|left, right| {
        left.due_at
            .cmp(&right.due_at)
            .then_with(|| right.priority.cmp(&left.priority))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut assignments = Vec::new();
    let mut deferred = Vec::new();
    for job in ordered {
        let mut best: Option<(usize, u64, u64, &str)> = None;
        let mut saw_time_overflow = false;
        for center_id in &job.eligible_centers {
            let index = *center_index
                .get(center_id.as_str())
                .expect("eligible centers were validated");
            let center = &centers[index];
            if !center.active {
                continue;
            }
            let starts_at = availability[index].max(center.available_from);
            let Some(finishes_at) = starts_at.checked_add(job.duration) else {
                saw_time_overflow = true;
                continue;
            };
            if finishes_at > center.shift_ends_at {
                continue;
            }
            let candidate = (index, starts_at, finishes_at, center.id.as_str());
            if best.is_none_or(|current| {
                candidate.1 < current.1 || (candidate.1 == current.1 && candidate.3 < current.3)
            }) {
                best = Some(candidate);
            }
        }

        if let Some((index, starts_at, finishes_at, center_id)) = best {
            availability[index] = finishes_at;
            assignments.push(Assignment {
                job_id: job.id.clone(),
                center_id: center_id.to_owned(),
                starts_at,
                finishes_at,
                minutes_late: finishes_at.saturating_sub(job.due_at),
            });
        } else if saw_time_overflow {
            return Err(SchedulingError::TimeOverflow);
        } else {
            deferred.push(job.id.clone());
        }
    }

    Ok(ProductionSchedule {
        assignments,
        deferred,
    })
}

#[cfg(test)]
mod tests {
    use super::{ProductionJob, SchedulingError, WorkCenter, schedule};

    fn center(id: &str, from: u64, until: u64) -> WorkCenter {
        WorkCenter {
            id: id.into(),
            available_from: from,
            shift_ends_at: until,
            active: true,
        }
    }

    fn job(id: &str, due_at: u64, priority: u32, duration: u64) -> ProductionJob {
        ProductionJob {
            id: id.into(),
            eligible_centers: vec!["line-a".into()],
            duration,
            due_at,
            priority,
            active: true,
        }
    }

    #[test]
    fn uses_due_date_then_priority_and_records_lateness() {
        let mut tie = job("tie", 20, 2, 4);
        tie.eligible_centers = vec!["line-a".into()];
        let result = schedule(
            &[center("line-a", 0, 20)],
            &[
                job("later", 15, 99, 2),
                job("z", 10, 2, 10),
                job("a", 10, 2, 3),
                tie,
            ],
        )
        .expect("valid schedule");
        assert_eq!(
            result
                .assignments
                .iter()
                .map(|assignment| assignment.job_id.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "z", "later", "tie"]
        );
        assert_eq!(result.assignments[1].minutes_late, 3);
        assert!(result.deferred.is_empty());
    }

    #[test]
    fn chooses_earliest_available_eligible_center_with_stable_ties() {
        let mut first = job("first", 10, 1, 4);
        first.eligible_centers = vec!["line-b".into(), "line-a".into()];
        let mut second = job("second", 10, 1, 3);
        second.eligible_centers = vec!["line-b".into(), "line-a".into()];
        let result = schedule(
            &[center("line-b", 0, 10), center("line-a", 0, 10)],
            &[first, second],
        )
        .expect("valid schedule");
        assert_eq!(result.assignments[0].center_id, "line-a");
        assert_eq!(result.assignments[1].center_id, "line-b");
    }

    #[test]
    fn defers_jobs_that_do_not_fit_or_have_only_inactive_centers() {
        let mut inactive = center("line-a", 0, 10);
        inactive.active = false;
        let mut blocked_job = job("blocked", 10, 1, 4);
        blocked_job.eligible_centers = vec!["line-a".into()];
        let result = schedule(&[inactive], &[blocked_job]).expect("valid schedule");
        assert!(result.assignments.is_empty());
        assert_eq!(result.deferred, vec!["blocked"]);

        let result = schedule(&[center("line-a", 0, 3)], &[job("too-long", 3, 1, 4)])
            .expect("valid schedule");
        assert_eq!(result.deferred, vec!["too-long"]);
    }

    #[test]
    fn validates_ids_eligibility_durations_and_shift_windows() {
        assert_eq!(
            schedule(&[center("line-a", 5, 4)], &[]),
            Err(SchedulingError::InvalidShift)
        );
        assert_eq!(
            schedule(&[center("line-a", 0, 10)], &[job("bad", 10, 1, 0)]),
            Err(SchedulingError::ZeroDuration)
        );
        let mut unknown = job("unknown", 10, 1, 1);
        unknown.eligible_centers = vec!["missing".into()];
        assert_eq!(
            schedule(&[center("line-a", 0, 10)], &[unknown]),
            Err(SchedulingError::UnknownCenter)
        );
        let mut duplicate = job("duplicate", 10, 1, 1);
        duplicate.eligible_centers = vec!["line-a".into(), "line-a".into()];
        assert_eq!(
            schedule(&[center("line-a", 0, 10)], &[duplicate]),
            Err(SchedulingError::DuplicateEligibleCenter)
        );
        assert_eq!(
            schedule(
                &[center("line-a", 0, 10)],
                &[job("same", 1, 1, 1), job("same", 2, 1, 1)]
            ),
            Err(SchedulingError::DuplicateId)
        );
    }

    #[test]
    fn reports_time_overflow_instead_of_wrapping() {
        assert_eq!(
            schedule(
                &[center("line-a", u64::MAX - 1, u64::MAX)],
                &[job("overflow", u64::MAX, 1, 2)]
            ),
            Err(SchedulingError::TimeOverflow)
        );
    }

    #[test]
    fn skips_overflowing_center_when_another_eligible_line_fits() {
        let mut batch = job("batch", u64::MAX, 1, 2);
        batch.eligible_centers = vec!["overflow".into(), "available".into()];
        let result = schedule(
            &[
                center("overflow", u64::MAX - 1, u64::MAX),
                center("available", 0, 10),
            ],
            &[batch],
        )
        .expect("one eligible center can fit");
        assert_eq!(result.assignments[0].center_id, "available");
        assert_eq!(result.assignments[0].finishes_at, 2);
    }
}
