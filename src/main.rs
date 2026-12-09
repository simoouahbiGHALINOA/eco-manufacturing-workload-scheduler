use eco_manufacturing_workload_scheduler::{ProductionJob, WorkCenter, schedule};

fn main() {
    let centers = [
        WorkCenter {
            id: "assembly-a".into(),
            available_from: 480,
            shift_ends_at: 960,
            active: true,
        },
        WorkCenter {
            id: "assembly-b".into(),
            available_from: 480,
            shift_ends_at: 960,
            active: true,
        },
    ];
    let jobs = [
        ProductionJob {
            id: "batch-204".into(),
            eligible_centers: vec!["assembly-a".into(), "assembly-b".into()],
            duration: 150,
            due_at: 720,
            priority: 8,
            active: true,
        },
        ProductionJob {
            id: "batch-205".into(),
            eligible_centers: vec!["assembly-a".into()],
            duration: 90,
            due_at: 840,
            priority: 3,
            active: true,
        },
    ];

    match schedule(&centers, &jobs) {
        Ok(plan) => println!("Production schedule: {plan:?}"),
        Err(error) => {
            eprintln!("production scheduling failed: {error:?}");
            std::process::exit(1);
        }
    }
}
