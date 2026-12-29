use criterion::{Criterion, black_box, criterion_group, criterion_main};
use runbox::process::ProcessManager;
use runbox::runtime::Runtime;
use runbox::runtime::git::GitRuntime;
use runbox::runtime::js_engine::strip_typescript;
use runbox::shell::Command;
use runbox::vfs::Vfs;

fn bench_command_parse(c: &mut Criterion) {
    c.bench_function("command_parse_complex", |b| {
        b.iter(|| {
            let cmd = Command::parse(black_box(
                "NODE_ENV=production API_KEY=test bun run src/index.ts --watch --hot",
            ))
            .expect("command parse should succeed");
            black_box(cmd.program);
        });
    });
}

fn bench_strip_typescript(c: &mut Criterion) {
    let ts = r#"
interface User {
    id: number;
    name: string;
}

type Status = "active" | "inactive";
import type { Config } from "./types";

export function mapUsers(input: Array<User>): Array<{ id: number; label: string }> {
    return input.map((u: User) => ({
        id: u.id,
        label: `${u.name}:${u.id}`,
    }));
}
"#;

    c.bench_function("strip_typescript_medium_file", |b| {
        b.iter(|| {
            let js = strip_typescript(black_box(ts)).expect("ts stripping should succeed");
            black_box(js.len());
        });
    });
}

fn bench_vfs_read_write(c: &mut Criterion) {
    c.bench_function("vfs_write_read_100_files", |b| {
        b.iter(|| {
            let mut vfs = Vfs::new();
            for i in 0..100 {
                let path = format!("/src/file_{i}.ts");
                let content = format!("export const value_{i}: number = {i};");
                vfs.write(&path, content.into_bytes())
                    .expect("write should succeed");
            }

            let mut total = 0usize;
            for i in 0..100 {
                let path = format!("/src/file_{i}.ts");
                total += vfs.read(&path).expect("read should succeed").len();
            }
            black_box(total);
        });
    });
}

fn bench_git_status_small_repo(c: &mut Criterion) {
    c.bench_function("git_status_small_repo", |b| {
        b.iter(|| {
            let mut vfs = Vfs::new();
            let mut pm = ProcessManager::new();
            let rt = GitRuntime;

            rt.exec(
                &Command::parse("git init").expect("parse git init"),
                &mut vfs,
                &mut pm,
            )
            .expect("git init");
            vfs.write("/src/main.ts", b"console.log('hi')".to_vec())
                .expect("write source");
            rt.exec(
                &Command::parse("git add .").expect("parse git add"),
                &mut vfs,
                &mut pm,
            )
            .expect("git add");
            rt.exec(
                &Command::parse(r#"git commit -m "bench""#).expect("parse git commit"),
                &mut vfs,
                &mut pm,
            )
            .expect("git commit");
            let out = rt
                .exec(
                    &Command::parse("git status").expect("parse git status"),
                    &mut vfs,
                    &mut pm,
                )
                .expect("git status");
            black_box(out.stdout.len());
        });
    });
}

criterion_group!(
    core_benchmarks,
    bench_command_parse,
    bench_strip_typescript,
    bench_vfs_read_write,
    bench_git_status_small_repo,
    bench_project
);
criterion_main!(core_benchmarks);

fn bench_project(c: &mut Criterion) {
    use runbox::{
        hotreload::HotReloader,
        preview::{PreviewConfig, PreviewManager},
        runtime::npm::{PackageCache, PackageCacheEntry},
        terminal::Terminal,
        vfs::{ChangeKind, FileChange},
        websocket::{WsChannel, WsMessage},
    };
    for depth in [3, 12] {
        let path = "/a".repeat(depth);
        let mut fs = Vfs::new();
        fs.write(&path, vec![42]).unwrap();
        c.bench_function(&format!("read_10k_depth_{depth}"), |b| {
            b.iter(|| {
                for _ in 0..10_000 {
                    black_box(fs.read(black_box(&path)).unwrap());
                }
            })
        });
    }
    for n in [100, 1000, 10000] {
        let mut fs = Vfs::new();
        for i in 0..n {
            fs.write(&format!("/src/{i}"), vec![1]).unwrap();
        }
        let old = fs.snapshot();
        fs.write("/src/0", vec![2]).unwrap();
        c.bench_function(&format!("snapshot_{n}"), |b| b.iter(|| fs.snapshot()));
        c.bench_function(&format!("diff_{n}"), |b| b.iter(|| fs.diff_snapshot(&old)));
        c.bench_function(&format!("size_{n}"), |b| b.iter(|| fs.dir_size("/src")));
        if n == 1000 {
            continue;
        }
        let entry = |i: u64| PackageCacheEntry {
            name: i.to_string(),
            version: "1".into(),
            integrity: String::new(),
            tarball_url: String::new(),
            cached_at: i,
            size_bytes: 1,
            dep_count: 0,
        };
        let mut cache = PackageCache::new(n);
        for i in 0..n {
            cache.record(entry(i as u64));
        }
        c.bench_function(&format!("replace_{n}"), |b| {
            b.iter(|| cache.record(entry(n as u64 - 1)))
        });
        let mut i = n as u64;
        c.bench_function(&format!("evict_{n}"), |b| {
            b.iter(|| {
                i += 1;
                cache.record(entry(i))
            })
        });
    }
    let mut ws = WsChannel::new();
    let mut term = Terminal::default();
    let mut preview = PreviewManager::new();
    let mut hot = HotReloader::new(0);
    let mut time = 0;
    for i in 0..1000 {
        ws.send(WsMessage::Reload { hard: true });
        term.add_history(i.to_string());
    }
    c.bench_function("ws_10k", |b| {
        b.iter(|| {
            for _ in 0..10000 {
                ws.send(black_box(WsMessage::Reload { hard: false }));
            }
        })
    });
    c.bench_function("terminal_10k", |b| {
        b.iter(|| {
            for i in 0..10000 {
                term.add_history(i.to_string());
            }
        })
    });
    c.bench_function("preview_10k", |b| {
        b.iter(|| {
            for i in 0..10000 {
                black_box(preview.start(PreviewConfig::default(), i));
            }
        })
    });
    c.bench_function("hot_10k", |b| {
        b.iter(|| {
            for _ in 0..10000 {
                time += 1;
                black_box(hot.feed(
                    vec![FileChange {
                        path: "/a.js".into(),
                        kind: ChangeKind::Modified,
                        reason: None,
                    }],
                    time,
                ));
            }
        })
    });
}
