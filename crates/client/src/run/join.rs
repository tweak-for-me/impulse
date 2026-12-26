use model::{Failure, FailureKind, Launch, Live, Plan, Process};

use super::{Result, Site, Stage, prepare, refuse_elevated, rule};

/// Attach to the pinned process only. A join must never discover or launch a replacement.
pub async fn join(process: Process, site: Site, plan: Plan, mut stage: impl FnMut(Stage)) -> Result<Live> {
    if plan.launch == Launch::Required {
        return Err(Failure::new(FailureKind::Restart));
    }
    let rule = rule(&plan.target, &site);
    let build = site.matched.and_then(|matched| matched.build);
    let prepared = prepare(&plan, &mut stage).await?;
    stage(Stage::WaitingForGame);
    agent::wait_pinned(&process, &rule).await?;
    refuse_elevated(&process).await?;
    stage(Stage::Attaching);
    let trainer = prepared.attach(process.clone(), build).await?;
    agent::wait_pinned(&process, &rule).await?;
    Ok(trainer)
}
