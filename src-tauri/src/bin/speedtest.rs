//! 上传测速工具（Task 16 后续）：验证不同 MASS_BATCH 下的上传速度与安装结果。
//! 用法:
//!   MINSTALL_MASS_BATCH=2 cargo run --bin speedtest -- <addr> <authkey> <bin>
//!   MINSTALL_MASS_BATCH=8 cargo run --bin speedtest -- <addr> <authkey> <bin>
use minstall_lib::i18n;
use std::time::Instant;

use minstall_lib::ble::connection::Manager;
use minstall_lib::protocol::{auth, watchface};

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("{}", i18n::speed_usage());
        std::process::exit(2);
    }
    let addr = &args[1];
    let authkey = &args[2];
    let bin_path = &args[3];
    let batch = std::env::var("MINSTALL_MASS_BATCH").unwrap_or_else(|_| "2".into());
    eprintln!("[speedtest] BATCH={batch}（MINSTALL_MASS_BATCH）");

    let mut mgr = Manager::new();
    let t0 = Instant::now();
    eprintln!("{}", i18n::speed_connect(addr));
    mgr.connect(addr)
        .await
        .unwrap_or_else(|error| panic!("{}: {error:?}", i18n::connect_failed()));
    eprintln!("{}", i18n::speed_connected(t0.elapsed()));

    let session = auth::authenticate(
        mgr.stream_mut()
            .unwrap_or_else(|error| panic!("{}: {error:?}", i18n::connection())),
        authkey,
        None,
    )
    .await
    .unwrap_or_else(|error| panic!("{}: {error:?}", i18n::auth_failed()));
    eprintln!("{}", i18n::speed_auth(t0.elapsed()));
    mgr.set_session(session);

    let session = mgr
        .session()
        .unwrap_or_else(|error| panic!("{}: {error:?}", i18n::no_session()));
    let t1 = Instant::now();
    let mut seq = session.seq;
    let data =
        std::fs::read(bin_path).unwrap_or_else(|error| panic!("{}: {error:?}", i18n::face_read()));
    match watchface::push(
        mgr.stream_mut()
            .unwrap_or_else(|error| panic!("{}: {error:?}", i18n::connection())),
        &session,
        data,
        &mut seq,
        |sent, total| {
            eprintln!("{}", i18n::speed_progress(sent, total));
        },
    )
    .await
    {
        Ok(outcome) => eprintln!("{}", i18n::speed_installed(t1.elapsed(), &outcome)),
        Err(e) => eprintln!("{}", i18n::speed_failed(e)),
    }
}
