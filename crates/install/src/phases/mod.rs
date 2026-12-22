mod backup;
mod boot;
mod check;
mod links;
mod login;
mod packages;
mod system;
mod verify;

pub const STEPS: &[&str] = &[
    check::STEP,
    backup::STEP,
    packages::STEP,
    links::STEP,
    system::STEP,
    login::STEP,
    boot::STEP,
    verify::STEP,
];
