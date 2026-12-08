#![forbid(unsafe_code)]
//! SigmaOS-extended-verification-module — LSM/integrity inspection.
//!
//! Reads /sys/kernel/security/{ima,evm,apparmor,tomoyo,...}
//! plus /sys/kernel/security/lsm for the active LSM list,
//! IMA policy + runtime measurement counters, and violation counts.

use std::path::Path;

/// Securityfs root.
pub const SECFS: &str = "/sys/kernel/security";

/// Active LSM modules from /sys/kernel/security/lsm.
pub fn lsm_list() -> Vec<String> {
    std::fs::read_to_string(format!("{SECFS}/lsm"))
        .map(|s| {
            s.split(',')
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// LSM modules present as directories under securityfs.
pub fn lsm_dirs() -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(SECFS) else {
        return Vec::new();
    };
    rd.flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect()
}

/// Read a securityfs file (returns None if absent/unreadable).
pub fn sec_read(name: &str) -> Option<String> {
    std::fs::read_to_string(format!("{SECFS}/{name}"))
        .ok()
        .map(|s| s.trim().to_string())
}

/// IMA policy digest count (approx rule count).
pub fn ima_policy_rules() -> usize {
    sec_read("ima/policy")
        .map(|p| {
            p.lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .count()
        })
        .unwrap_or(0)
}

/// IMA runtime measurements count.
pub fn ima_measurements() -> Option<u64> {
    sec_read("ima/runtime_measurements_count").and_then(|s| s.parse().ok())
}

/// IMA violations count.
pub fn ima_violations() -> Option<u64> {
    sec_read("ima/violations").and_then(|s| s.parse().ok())
}

/// AppArmor enabled? (lsm list + /sys/module/apparmor/parameters/enabled)
pub fn apparmor_enabled() -> bool {
    lsm_list().iter().any(|l| l == "apparmor")
        || std::fs::read_to_string("/sys/module/apparmor/parameters/enabled")
            .map(|s| s.trim() == "Y")
            .unwrap_or(false)
}

/// SELinux enabled? (selinuxfs or /sys/fs/selinux)
pub fn selinux_enabled() -> bool {
    Path::new("/sys/fs/selinux").exists()
        || std::fs::read_to_string("/sys/fs/selinux/enforce").is_ok()
}

/// Lockdown mode.
pub fn lockdown_mode() -> Option<String> {
    sec_read("lockdown").or_else(|| {
        std::fs::read_to_string("/sys/kernel/security/lockdown")
            .ok()
            .map(|s| s.trim().to_string())
    })
}

/// EVM status (enabled via lsm list + evm dir).
pub fn evm_present() -> bool {
    lsm_dirs().iter().any(|d| d == "evm")
}

/// Integrity audit findings.
pub fn audit() -> Vec<String> {
    let mut out = Vec::new();
    let lsms = lsm_list();
    if lsms.is_empty() {
        out.push("LSM list empty — securityfs may not be mounted".into());
    } else if !lsms
        .iter()
        .any(|l| l == "apparmor" || l == "selinux" || l == "tomoyo" || l == "smack")
    {
        out.push(format!("no major MAC LSM active (lsm={})", lsms.join(",")));
    }
    if let Some(v) = ima_violations() {
        if v > 0 {
            out.push(format!("IMA violations: {v}"));
        }
    }
    if ima_policy_rules() == 0 && sec_read("ima/policy").is_some() {
        out.push("IMA policy present but no rules parsed".into());
    }
    out
}

/// Posture score: MAC + IMA + lockdown coverage.
pub fn score() -> u8 {
    let mut s = 0u8;
    let lsms = lsm_list();
    if lsms.iter().any(|l| l == "apparmor" || l == "selinux") {
        s += 40;
    }
    if ima_measurements().is_some() {
        s += 30;
    }
    if lockdown_mode().is_some() {
        s += 20;
    }
    if evm_present() {
        s += 10;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsm_list_live() {
        let l = lsm_list();
        // on any modern kernel this is non-empty
        assert!(!l.is_empty());
    }

    #[test]
    fn ima_fields_parse() {
        // don't assert nonzero — VM may have none
        let _ = ima_measurements();
        let _ = ima_violations();
        let _ = ima_policy_rules();
    }

    #[test]
    fn score_bounded() {
        assert!(score() <= 100);
    }
}
