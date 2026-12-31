mod builder;
mod exercise;
use anyhow::Result;
use std::path::PathBuf;
use std::sync::LazyLock;

/// 中文 rustlings 仓库根目录
pub static RUSTLINGS_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    std::env::var_os("RUSTLINGS_DIR")
        .unwrap_or("../rustlings-zh-cn/".into())
        .into()
});

/// 英文原版 rustlings 仓库根目录
pub static EN_RUSTLINGS_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    std::env::var_os("EN_RUSTLINGS_DIR")
        .unwrap_or("../rustlings/".into())
        .into()
});

fn main() -> Result<()> {
    builder::build_all()
}
