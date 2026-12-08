#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-integrity — LSM/integrity CLI.
//!
//! Usage:
//!   sigmaos-integrity status   # LSM list + IMA counters
//!   sigmaos-integrity audit    # findings
//!   sigmaos-integrity score    # 0-100
//!   sigmaos-integrity lsm      # LSM modules only
//!   sigmaos-integrity ima      # IMA details

use extended_verification_module as lib;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str).unwrap_or("status") {
        "status" => {
            let lsms = lib::lsm_list();
            println!("lsm:        {}", lsms.join(", "));
            println!(
                "ima measured: {}",
                lib::ima_measurements()
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "n/a".into())
            );
            println!(
                "ima violations: {}",
                lib::ima_violations()
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "n/a".into())
            );
            println!("ima rules:   {}", lib::ima_policy_rules());
            println!("apparmor:    {}", lib::apparmor_enabled());
            println!("selinux:     {}", lib::selinux_enabled());
            println!("evm:         {}", lib::evm_present());
            println!(
                "lockdown:    {}",
                lib::lockdown_mode().unwrap_or_else(|| "none".into())
            );
            println!("score:       {}/100", lib::score());
            ExitCode::SUCCESS
        }
        "lsm" => {
            for l in lib::lsm_list() {
                println!("{l}");
            }
            ExitCode::SUCCESS
        }
        "ima" => {
            if let Some(p) = lib::sec_read("ima/policy") {
                for l in p.lines().take(20) {
                    println!("{l}");
                }
                if lib::ima_policy_rules() > 20 {
                    println!("# ... {} rules total", lib::ima_policy_rules());
                }
            } else {
                println!("no IMA policy readable");
            }
            ExitCode::SUCCESS
        }
        "audit" => {
            let a = lib::audit();
            if a.is_empty() {
                println!("integrity OK");
                ExitCode::SUCCESS
            } else {
                for f in &a {
                    println!("FINDING {f}");
                }
                ExitCode::FAILURE
            }
        }
        "score" => {
            println!("{}", lib::score());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: sigmaos-integrity <status|lsm|ima|audit|score>");
            ExitCode::from(2)
        }
    }
}
