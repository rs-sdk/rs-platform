# Performance budget and profiling plan

Do not label the application “blazingly fast” based on language choice alone. Establish a measured baseline on each supported device.

## Record these metrics

- Cold-start and warm-start time.
- Idle and peak resident memory.
- Idle CPU usage and wakeups.
- Battery impact during representative sessions on mobile/laptops.
- p50 and p95 latency for important use cases.
- Frontend input-to-render latency and large-list rendering cost.
- IPC payload size, frequency, and serialization time.
- Database query latency and migration time once persistence is added.

## Runtime rules

- Use Tokio for I/O-bound concurrency. Never block its async worker threads with long CPU work.
- Use `spawn_blocking` for occasional blocking operations; use a bounded Rayon pool for sustained parallel CPU workloads when benchmarks show a benefit.
- Put explicit limits on task queues, request concurrency, and in-memory caches.
- Define cancellation and backpressure for streams before adding subscriptions or background jobs.
- Batch IPC and network operations. Prefer incremental updates over repeated full-state transfer.
- Avoid unnecessary clones and conversions, but do not introduce complex ownership or unsafe code without profiler evidence.
- Measure release builds on physical hardware. Debug-build performance is not representative.

## Benchmark policy

Add Criterion benchmarks for stable, CPU-intensive domain operations once those operations exist. Store benchmark methodology and machine details with results; avoid absolute CI timing gates on shared runners. Use regression thresholds only on stable, controlled hardware.
