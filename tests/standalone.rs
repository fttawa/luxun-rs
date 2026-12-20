//! 慢速验收。每份源码都在空目录中编译，不向 rustc 提供本 crate。
use luxun_rs::WORKS;
use std::{
    env, fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

#[test]
#[ignore = "逐个编译、链接和运行独立程序"]
fn standalone() {
    let jobs = WORKS
        .iter()
        .flat_map(|w| {
            [false, true]
                .into_iter()
                .filter(move |alt| !*alt || w.choice.is_some())
                .map(move |alt| (w, alt))
        })
        .collect::<Vec<_>>();
    let cursor = AtomicUsize::new(0);
    let workers = thread::available_parallelism()
        .map_or(2, usize::from)
        .clamp(1, 6);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "luxun-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    fs::create_dir_all(&root).unwrap();
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let i = cursor.fetch_add(1, Ordering::Relaxed);
                    let Some(&(w, alt)) = jobs.get(i) else { break };
                    let dir = root.join(format!("{}-{alt}", w.id));
                    fs::create_dir(&dir).unwrap();
                    let exe = dir.join(format!("read{}", env::consts::EXE_SUFFIX));
                    fs::write(dir.join("read.rs"), w.program(alt)).unwrap();
                    let build = Command::new(&rustc)
                        .env("TEMP", &dir)
                        .env("TMP", &dir)
                        .env("TMPDIR", &dir)
                        .args([
                            "--edition=2024",
                            "-Dwarnings",
                            "-Cdebuginfo=0",
                            "read.rs",
                            "-o",
                        ])
                        .arg(&exe)
                        .current_dir(&dir)
                        .output()
                        .unwrap();
                    assert!(
                        build.status.success(),
                        "{} {alt} {:?}\n{}",
                        w.id,
                        dir,
                        String::from_utf8_lossy(&build.stderr)
                    );
                    let run = Command::new(&exe).current_dir(&dir).output().unwrap();
                    assert!(
                        run.status.success() && run.stderr.is_empty(),
                        "{} {alt}",
                        w.id
                    );
                    assert_eq!(
                        String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
                        format!("{}\n", w.read(alt)),
                        "{} {alt}",
                        w.id
                    );
                    for path in fs::read_dir(&dir).unwrap() {
                        fs::remove_file(path.unwrap().path()).unwrap();
                    }
                    fs::remove_dir(dir).unwrap();
                    if (i + 1).is_multiple_of(100) {
                        eprintln!("已检查约 {} / {}", i + 1, jobs.len());
                    }
                }
            });
        }
    });
    fs::remove_dir(root).unwrap();
    eprintln!("逐份检查通过，共 {} 个独立程序。", jobs.len());
}
