use super::{Result, Snapshot};
use homefolio::usb::{Phone, png_size, read};
use std::time::Instant;

fn sample(phone: &mut Phone) -> Result<Snapshot> {
    let snapshot = Snapshot::parse(phone.source.clone())?;
    let sample = snapshot.report_and_sample()?;
    let started = Instant::now();
    let mut sizes = Vec::new();
    for id in sample {
        let size = phone.icon(id)?.as_deref().and_then(png_size);
        sizes.push(match size {
            Some((w, h)) => format!("{w}x{h}"),
            None => "unavailable".into(),
        });
    }
    println!(
        "PNG headers=[{}] elapsed_ms={}",
        sizes.join(", "),
        started.elapsed().as_millis()
    );
    Ok(snapshot)
}

pub(super) fn probe() -> Result<()> {
    let mut phone = read()?;
    println!("{}", phone.label);
    println!("Read 1");
    let first = sample(&mut phone)?;
    println!("Read 2 (fresh service connections)");
    phone.reread()?;
    let second = sample(&mut phone)?;
    let layout = first.state == second.state;
    let metrics = first.metrics == second.metrics;
    let apps = first.inventory == second.inventory;
    println!("Equal across reads: layout={layout} metrics={metrics} inventory={apps}");
    if !(layout && metrics && apps) {
        return Err("Reads differ. Investigate before relying on this snapshot");
    }
    Ok(())
}
