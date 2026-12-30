//! Files that only MacDots creates in the system, for the installer and `mac restaurar`.

/// Relative to `/`. If they were not there before, restoring sets them aside.
pub const OWN: [&str; 29] = [
    "etc/sddm.conf.d/zz-macdots.conf",
    "etc/grub.d/99_macdots",
    "etc/mkinitcpio.conf.d/90-macdots-plymouth.conf",
    "etc/mkinitcpio.conf.d/99-macdots-nvidia.conf",
    "etc/modprobe.d/macdots-wifi.conf",
    "etc/modprobe.d/mt7925e.conf",
    "etc/modprobe.d/macdots-nvidia.conf",
    "etc/NetworkManager/conf.d/99-macdots-wifi.conf",
    "etc/sysctl.d/99-macdots-performance.conf",
    "etc/sysctl.d/99-macdots-security.conf",
    "etc/sysctl.d/99-macdots-usb.conf",
    "etc/sysctl.d/99-macdots-zram.conf",
    "etc/systemd/journald.conf.d/20-macdots-usb.conf",
    "etc/systemd/zram-generator.conf",
    "etc/systemd/system/max-performance.service",
    "etc/systemd/system/scx-sched.service",
    "etc/systemd/system/display-manager.service",
    "etc/systemd/system/getty@tty1.service.d",
    "etc/snapper/configs/root",
    "etc/ssh/sshd_config.d/50-macdots.conf",
    "usr/share/macdots",
    "usr/share/plymouth/themes/macdots",
    "usr/share/sddm/themes/macdots",
    "boot/grub/themes/macdots",
    "boot/syslinux/macdots.png",
    "boot/macdots",
    "boot/efi/macdots",
    "efi/macdots",
    "var/lib/macdots",
];

/// Services that the installer turns on. Restoring turns off those that were not before.
pub const UNITS: [&str; 27] = [
    "NetworkManager.service",
    "systemd-resolved.service",
    "systemd-timesyncd.service",
    "bluetooth.service",
    "fstrim.timer",
    "paccache.timer",
    "pkgfile-update.timer",
    "power-profiles-daemon.service",
    "tuned-ppd.service",
    "iio-sensor-proxy.service",
    "switcheroo-control.service",
    "qemu-guest-agent.service",
    "vmtoolsd.service",
    "vboxservice.service",
    "nvidia-suspend.service",
    "nvidia-hibernate.service",
    "nvidia-resume.service",
    "thermald.service",
    "ananicy-cpp.service",
    "sddm.service",
    "ufw.service",
    "sshguard.service",
    "snapper-cleanup.timer",
    "grub-btrfsd.service",
    "max-performance.service",
    "scx-sched.service",
    "NetworkManager-wait-online.service",
];

/// Name in 1.x and name now. The copies made by 1.x list the old ones.
pub const RENAMED: [(&str, &str); 10] = [
    (
        "etc/mkinitcpio.conf.d/99-mac-nvidia.conf",
        "etc/mkinitcpio.conf.d/99-macdots-nvidia.conf",
    ),
    (
        "etc/modprobe.d/99-wifi-rendimiento.conf",
        "etc/modprobe.d/macdots-wifi.conf",
    ),
    (
        "etc/modprobe.d/nvidia-dotfiles.conf",
        "etc/modprobe.d/macdots-nvidia.conf",
    ),
    (
        "etc/NetworkManager/conf.d/99-wifi-rendimiento.conf",
        "etc/NetworkManager/conf.d/99-macdots-wifi.conf",
    ),
    (
        "etc/sysctl.d/99-rendimiento.conf",
        "etc/sysctl.d/99-macdots-performance.conf",
    ),
    (
        "etc/sysctl.d/99-macdots-seguridad.conf",
        "etc/sysctl.d/99-macdots-security.conf",
    ),
    (
        "etc/sysctl.d/99-zram.conf",
        "etc/sysctl.d/99-macdots-zram.conf",
    ),
    (
        "etc/default/grub.antes-de-macdots",
        "etc/default/grub.macdots-backup",
    ),
    (
        "etc/pacman.conf.antes-de-macdots",
        "etc/pacman.conf.macdots-backup",
    ),
    (
        "etc/sddm.conf.antes-de-macdots",
        "etc/sddm.conf.macdots-backup",
    ),
];

/// The name a file has now, whichever version wrote it down.
pub fn current(path: &str) -> &str {
    RENAMED
        .iter()
        .find(|(old, _)| *old == path)
        .map_or(path, |(_, new)| new)
}

/// The name it had in 1.x.
pub fn previous(path: &str) -> Option<&'static str> {
    RENAMED
        .iter()
        .find(|(_, new)| *new == path)
        .map(|(old, _)| *old)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_names_lead_to_the_same_file() {
        for (old, new) in RENAMED {
            assert_eq!(current(old), new);
            assert_eq!(current(new), new);
            assert_eq!(previous(new), Some(old));
            assert!(!OWN.contains(&old));
        }
        assert_eq!(previous("etc/grub.d/99_macdots"), None);
    }
}
