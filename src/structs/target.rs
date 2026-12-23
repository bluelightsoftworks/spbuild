use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use strum_macros::EnumString;

#[derive(Deserialize, Serialize, Clone, PartialEq, EnumString, Debug)]
pub enum CppVersion {
    #[serde(rename = "11")]
    #[strum(serialize = "11")]
    Cpp11,
    #[serde(rename = "14")]
    #[strum(serialize = "14")]
    Cpp14,
    #[serde(rename = "17")]
    #[strum(serialize = "17")]
    Cpp17,
    #[serde(rename = "20")]
    #[strum(serialize = "20")]
    Cpp20,
    #[serde(rename = "23")]
    #[strum(serialize = "23")]
    Cpp23,
}

#[derive(Deserialize, Serialize, Clone, PartialEq, EnumString, Debug)]
pub enum Architecture {
    #[serde(rename = "x86")]
    #[strum(serialize = "x86")]
    X86,
    #[serde(rename = "x86_64")]
    #[strum(serialize = "x86_64")]
    X64,
    #[serde(rename = "arm")]
    #[strum(serialize = "arm")]
    Arm,
    #[serde(rename = "aarch64")]
    #[strum(serialize = "aarch64")]
    Arm64,
    #[serde(rename = "riscv64")]
    #[strum(serialize = "riscv64")]
    Riscv64,
}

//TODO: These may not be the right platforms.. Maybe we'll have to make this more precise
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, EnumString)]
pub enum Platform {
    #[serde(rename = "win")]
    #[serde(alias = "windows")]
    #[strum(serialize = "win")]
    #[strum(serialize = "windows")]
    Win,
    #[serde(rename = "linux")]
    #[strum(serialize = "linux")]
    Linux,
    #[serde(rename = "macos-25.2")]
    #[serde(alias = "macos")]
    #[strum(serialize = "macos-25.2")]
    #[strum(serialize = "macos")]
    MacOS252,

    #[serde(rename = "unknown")]
    #[strum(serialize = "unknown")]
    Unknown,
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Architecture::X86 => write!(f, "x86"),
            Architecture::X64 => write!(f, "x86_64"),
            Architecture::Arm => write!(f, "arm"),
            Architecture::Arm64 => write!(f, "aarch64"),
            Architecture::Riscv64 => write!(f, "riscv64"),
        }
    }
}

impl Architecture {
    pub fn to_gcc_target_arch(&self) -> String {
        match self {
            Architecture::X86 => "i686".to_string(),
            Architecture::X64 => "x86_64".to_string(),
            Architecture::Arm => "arm".to_string(),
            Architecture::Arm64 => "aarch64".to_string(),
            Architecture::Riscv64 => "riscv64".to_string(),
        }
    }
}

impl Architecture {
    pub fn new(arch_str: &str) -> Result<Self, String> {
        Architecture::from_str(arch_str)
            .map_err(|_| format!("Unsupported architecture: {}", arch_str))
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Platform::Win => write!(f, "windows"),
            Platform::Linux => write!(f, "linux"),
            Platform::MacOS252 => write!(f, "macos"),
            Platform::Unknown => write!(f, "unknown"),
        }
    }
}

impl PartialEq<Platform> for &Platform {
    fn eq(&self, other: &Platform) -> bool {
        matches!(
            (self, other),
            (Platform::Win, Platform::Win)
                | (Platform::Linux, Platform::Linux)
                | (Platform::MacOS252, Platform::MacOS252)
        )
    }
}

impl Platform {
    pub fn new(platform_str: &str) -> Result<Self, String> {
        Platform::from_str(platform_str)
            .map_err(|_| format!("Unsupported platform: {}", platform_str))
    }

    pub fn to_gcc_target_platform(&self) -> String {
        match self {
            Platform::Win => "w64-mingw32".to_string(),
            Platform::Linux => "linux-gnu".to_string(),
            Platform::MacOS252 => "apple-darwin-25.2".to_string(),
            Platform::Unknown => "unknown".to_string(),
        }
    }
}

impl fmt::Display for CppVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CppVersion::Cpp11 => write!(f, "C++11"),
            CppVersion::Cpp14 => write!(f, "C++14"),
            CppVersion::Cpp17 => write!(f, "C++17"),
            CppVersion::Cpp20 => write!(f, "C++20"),
            CppVersion::Cpp23 => write!(f, "C++23"),
        }
    }
}
