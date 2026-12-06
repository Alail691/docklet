use std::path::PathBuf;

/// 运行时可被 DOCKLET_ROOT 覆盖，方便在仓库内做开发测试。
pub fn state_root() -> PathBuf {
    std::env::var("DOCKLET_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/var/lib/docklet"))
}

pub fn layers_dir() -> PathBuf {
    state_root().join("layers")
}

pub fn images_dir() -> PathBuf {
    state_root().join("images")
}

pub fn containers_dir() -> PathBuf {
    state_root().join("containers")
}

pub fn cache_dir() -> PathBuf {
    state_root().join("cache")
}

pub fn container_dir(id: &str) -> PathBuf {
    containers_dir().join(id)
}
