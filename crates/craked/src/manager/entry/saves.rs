use super::*;
use crate::manager::routes::{KernelExpiry, TEST_KERNEL};

const TUNNEL: &str = "nordbank";
const DEVICE: &str = "utun97";

fn info(device_name: &str) -> TunnelInfo {
    TunnelInfo {
        device: device_name.into(),
        domains: vec!["nordbank.internal".into()],
        dns: vec![Ipv4Addr::LOCALHOST],
        ..TunnelInfo::default()
    }
}

// Documentation addresses used by the host commands.
use super::{HOST, OTHER};

async fn seeded() -> (tempfile::TempDir, Arc<Manager>) {
    let dir = tempfile::tempdir().unwrap();
    let m = manager(dir.path());
    m.add_host(TUNNEL, HOST).await.unwrap();
    (dir, m)
}

#[tokio::test]
async fn refresh_failure_preserves_connection_and_device_replacement() {
    let (dir, m) = seeded().await;
    m.pin(TUNNEL, OTHER).await.unwrap();
    let file = dir.path().join("hosts.json");
    let saved = std::fs::read(&file).unwrap();
    std::fs::create_dir(dir.path().join("hosts.tmp")).unwrap();
    for (device, first) in [(DEVICE, true), ("utun96", false)] {
        if !first {
            m.lost_gateway(TUNNEL, "Nordbank");
            assert!(m.is_routed(TUNNEL));
        }
        let left = KernelExpiry(vec![(HOST.parse().unwrap(), 60)]);
        TEST_KERNEL.set(Some(left));
        m.tunnel_up(TUNNEL, "Nordbank", info(device), first)
            .await
            .unwrap();
        // Read when the device was replaced, not before the first connection.
        assert_eq!(TEST_KERNEL.take().is_none(), !first);
        assert!(m.is_routed(TUNNEL));
        let owner = m.tunnel_of_device(device).unwrap();
        assert_eq!(
            m.tunnels.lock().unwrap().get(&owner).unwrap().state,
            TunnelState::Connected
        );
        assert_eq!(owner, TUNNEL);
        assert_eq!(std::fs::read(&file).unwrap(), saved);
        for address in [HOST, OTHER] {
            assert!(
                m.hosts
                    .lock()
                    .unwrap()
                    .tunnel(TUNNEL)
                    .covers(address.parse::<IpAddr>().unwrap())
            );
            #[cfg(target_os = "macos")]
            assert!(m.routing.has_test_route(TUNNEL, address.parse().unwrap()));
        }
    }
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn visible_pin_survives_failed_directory_sync_and_retry() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, m) = seeded().await;
    m.tunnel_up(TUNNEL, "Nordbank", info(DEVICE), true)
        .await
        .unwrap();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o300)).unwrap();
    let result = m.pin(TUNNEL, OTHER).await;
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        result.unwrap_err().to_string(),
        crake_proto::save_uncertain()
    );
    let target = OTHER.parse().unwrap();
    assert!(
        HostStore::load(&dir.path().join("hosts.json"))
            .tunnel(TUNNEL)
            .pinned
            .contains(&target)
    );
    assert!(m.routing.has_test_route(TUNNEL, target));
    m.pin(TUNNEL, OTHER).await.unwrap();
    assert!(m.routing.has_test_route(TUNNEL, target));
    assert!(m.pin(TUNNEL, OTHER).await.is_err());
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn visible_forget_survives_failed_directory_sync_and_retry() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, m) = seeded().await;
    m.tunnel_up(TUNNEL, "Nordbank", info(DEVICE), true)
        .await
        .unwrap();
    let target: Target = HOST.parse().unwrap();
    assert!(m.routing.has_test_route(TUNNEL, target));
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o300)).unwrap();
    let result = m.forget(TUNNEL, HOST).await;
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        result.unwrap_err().to_string(),
        crake_proto::save_uncertain()
    );
    assert!(
        !HostStore::load(&dir.path().join("hosts.json"))
            .tunnel(TUNNEL)
            .covers(target.addr())
    );
    assert!(!m.routing.has_test_route(TUNNEL, target));
    // Simulate a stale backend after the first attempt.
    m.routing
        .add_learned(TUNNEL, target.addr(), 60)
        .await
        .unwrap();
    assert!(m.routing.has_test_route(TUNNEL, target));
    m.forget(TUNNEL, HOST).await.unwrap();
    assert!(!m.routing.has_test_route(TUNNEL, target));
    assert!(m.forget(TUNNEL, HOST).await.is_err());
}

#[cfg(target_os = "macos")]
async fn uncertain(
    dir: &tempfile::TempDir,
    edit: impl std::future::Future<Output = Result<String>>,
) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o300)).unwrap();
    let result = edit.await;
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        result.unwrap_err().to_string(),
        crake_proto::save_uncertain()
    );
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn uncertain_manual_add_installs_the_visible_pin() {
    let (dir, m) = seeded().await;
    m.tunnel_up(TUNNEL, "Nordbank", info(DEVICE), true)
        .await
        .unwrap();
    uncertain(&dir, m.add(TUNNEL, &OTHER.parse().unwrap())).await;
    assert!(m.routing.has_test_route(TUNNEL, OTHER.parse().unwrap()));
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn uncertain_manual_removal_drops_both_routes() {
    let (dir, m) = seeded().await;
    m.tunnel_up(TUNNEL, "Nordbank", info(DEVICE), true)
        .await
        .unwrap();
    m.add(TUNNEL, &OTHER.parse().unwrap()).await.unwrap();
    uncertain(&dir, m.forget(TUNNEL, OTHER)).await;
    assert!(!m.routing.has_test_route(TUNNEL, OTHER.parse().unwrap()));
    m.forget(TUNNEL, OTHER).await.unwrap();
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn uncertain_unpin_releases_the_pin_when_learning_is_forgotten() {
    let (dir, m) = seeded().await;
    m.pin(TUNNEL, OTHER).await.unwrap();
    m.tunnel_up(TUNNEL, "Nordbank", info(DEVICE), true)
        .await
        .unwrap();
    uncertain(&dir, m.unpin(TUNNEL, OTHER)).await;
    assert!(m.routing.has_test_route(TUNNEL, OTHER.parse().unwrap()));
    m.forget(TUNNEL, OTHER).await.unwrap();
    assert!(!m.routing.has_test_route(TUNNEL, OTHER.parse().unwrap()));
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn uncertain_bulk_removal_drops_learned_routes() {
    let (dir, m) = seeded().await;
    m.tunnel_up(TUNNEL, "Nordbank", info(DEVICE), true)
        .await
        .unwrap();
    uncertain(&dir, m.forget_learned(TUNNEL)).await;
    assert!(!m.routing.has_test_route(TUNNEL, HOST.parse().unwrap()));
}
