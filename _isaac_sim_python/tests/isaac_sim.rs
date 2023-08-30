//! Run isaac_sim tests.

#[cfg(test)]
mod tests {
    use isaac_sim::prelude::*;

    #[test]
    fn app_headless() -> IsaacSimResult<()> {
        let _ = SimulationApp::new(SimulationConfig::builder().headless(false).build()?)?;

        std::thread::sleep(std::time::Duration::from_secs(30));

        Ok(())
    }
}
