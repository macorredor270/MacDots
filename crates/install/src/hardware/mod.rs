mod compat;
mod detect;
mod power;
mod wifi;

pub const STEPS: &[&str] = &[detect::STEP, power::STEP, wifi::STEP, compat::STEP];
