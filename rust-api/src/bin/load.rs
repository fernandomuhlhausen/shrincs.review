//! Mock traffic for comparing the two servers: `load <port> <requests.jsonl> <seconds> <rate per second, 0 = as fast as possible> [connections]`.
//! Each line is `{"name", "weight", "head", "body"}`. At a fixed rate, latency counts from when a request was due, so a stall is not hidden.
use serde_json::Value;
use std::{collections::BTreeMap, sync::{Arc, Mutex}, time::{Duration, Instant}};
use tokio::{io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader}, net::TcpStream, sync::mpsc};

async fn send(c: &mut BufReader<TcpStream>, req: &[u8]) -> std::io::Result<(u16, usize)> {
    c.get_mut().write_all(req).await?;
    let (mut line, mut status, mut length) = (String::new(), 0, None);
    loop {
        line.clear();
        if c.read_line(&mut line).await? == 0 { return Err(std::io::ErrorKind::UnexpectedEof.into()) }
        let l = line.trim_end().to_ascii_lowercase();
        if l.is_empty() { break }
        if status == 0 { status = l.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or(0) }
        if let Some(n) = l.strip_prefix("content-length:") { length = n.trim().parse::<usize>().ok() }
    }
    let mut buf = vec![];
    // MCP reports errors inside a 200.
    let rpc_error = |b: &[u8]| b.len() < 2_000 && b.windows(8).any(|w| w == b"\"error\":");
    if let Some(n) = length {
        buf.resize(n, 0);
        c.read_exact(&mut buf).await?;
        return Ok((if rpc_error(&buf) { 0 } else { status }, n));
    }
    let (mut total, mut bad) = (0, false);
    loop {
        line.clear();
        c.read_line(&mut line).await?;
        let n = usize::from_str_radix(line.trim(), 16).unwrap_or(0);
        buf.resize(n + 2, 0);
        c.read_exact(&mut buf).await?;
        if n == 0 { return Ok((if bad { 0 } else { status }, total)) }
        bad |= total == 0 && rpc_error(&buf);
        total += n;
    }
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (port, secs, rate): (u16, f64, f64) = (a[1].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    let conns: usize = a.get(5).map_or(64, |c| c.parse().unwrap());
    let reqs: Vec<(String, Vec<u8>)> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| {
        let v: Value = serde_json::from_str(l).unwrap();
        (v["name"].as_str().unwrap().into(), format!("{}{}", v["head"].as_str().unwrap(), v["body"].as_str().unwrap_or("")).into_bytes())
    }).collect();
    let (reqs, stats) = (Arc::new(reqs), Arc::new(Mutex::new(BTreeMap::<String, (Vec<f64>, usize, usize)>::new())));
    let (tx, rx) = mpsc::unbounded_channel::<(usize, Instant)>();
    let rx = Arc::new(tokio::sync::Mutex::new(rx));
    let (start, end) = (Instant::now(), Instant::now() + Duration::from_secs_f64(secs));
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let workers: Vec<_> = (0..conns).map(|_| {
        let (reqs, stats, rx, next) = (reqs.clone(), stats.clone(), rx.clone(), next.clone());
        tokio::spawn(async move {
            let mut c = None;
            loop {
                let (i, due) = if rate == 0.0 {
                    if Instant::now() >= end { return }
                    (next.fetch_add(1, std::sync::atomic::Ordering::Relaxed), Instant::now())
                } else {
                    let Some(x) = rx.lock().await.recv().await else { return };
                    x
                };
                let (name, req) = &reqs[i % reqs.len()];
                if c.is_none() { c = TcpStream::connect(("127.0.0.1", port)).await.ok().map(|s| { let _ = s.set_nodelay(true); BufReader::with_capacity(1 << 18, s) }) }
                let got = match &mut c { Some(s) => send(s, req).await, None => Err(std::io::ErrorKind::NotConnected.into()) };
                if got.is_err() { c = None }
                let mut s = stats.lock().unwrap();
                let e = s.entry(name.clone()).or_default();
                e.0.push(due.elapsed().as_secs_f64() * 1000.0);
                match got { Ok((200, n)) => e.2 += n, _ => e.1 += 1 }
            }
        })
    }).collect();
    if rate > 0.0 {
        let mut i = 0;
        loop {
            let due = start + Duration::from_secs_f64(i as f64 / rate);
            if due >= end { break }
            tokio::time::sleep_until(due.into()).await;
            tx.send((i, due)).unwrap();
            i += 1;
        }
    }
    drop(tx);
    for w in workers { w.await.unwrap() }
    let took = start.elapsed().as_secs_f64();
    let stats = stats.lock().unwrap();
    let show = |name: &str, mut v: Vec<f64>, bad: usize, bytes: usize| {
        v.sort_by(f64::total_cmp);
        let p = |q: f64| v[((v.len() as f64 * q) as usize).min(v.len() - 1)];
        println!("{name:<22} {:>8} {:>9.0}/s  p50 {:>8.2}  p99 {:>9.2}  max {:>9.2} ms  failed {bad}  {:.0} MB", v.len(), v.len() as f64 / took, p(0.5), p(0.99), p(1.0), bytes as f64 / 1e6);
    };
    for (n, (v, b, s)) in stats.iter() { show(n, v.clone(), *b, *s) }
    show("ALL", stats.values().flat_map(|s| s.0.clone()).collect(), stats.values().map(|s| s.1).sum(), stats.values().map(|s| s.2).sum());
}
