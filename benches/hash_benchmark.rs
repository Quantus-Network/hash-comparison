use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use rand::{thread_rng, RngCore};
use sha2::{Digest, Sha224, Sha256, Sha384, Sha512};
use sha3::{Sha3_224, Sha3_256, Sha3_384, Sha3_512, Shake128, Shake256};
use sha3::digest::{ExtendableOutput, Update, XofReader};

fn generate_data(size: usize) -> Vec<u8> {
    let mut data = vec![0u8; size];
    thread_rng().fill_bytes(&mut data);
    data
}

fn bench_sha2_224(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA2-224");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha224::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha2_256(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA2-256");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha256::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha2_384(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA2-384");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha384::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha2_512(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA2-512");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha512::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha3_224(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA3-224");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha3_224::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha3_256(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA3-256");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha3_256::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha3_384(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA3-384");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha3_384::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_sha3_512(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHA3-512");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Sha3_512::new();
                Digest::update(&mut hasher, black_box(data));
                black_box(hasher.finalize())
            })
        });
    }
    group.finish();
}

fn bench_shake128(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHAKE128");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Shake128::default();
                Update::update(&mut hasher, black_box(data));
                let mut output = [0u8; 32];
                hasher.finalize_xof().read(&mut output);
                black_box(output)
            })
        });
    }
    group.finish();
}

fn bench_shake256(c: &mut Criterion) {
    let mut group = c.benchmark_group("SHAKE256");
    
    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        let data = generate_data(*size);
        group.throughput(Throughput::Bytes(*size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| {
                let mut hasher = Shake256::default();
                Update::update(&mut hasher, black_box(data));
                let mut output = [0u8; 32];
                hasher.finalize_xof().read(&mut output);
                black_box(output)
            })
        });
    }
    group.finish();
}

fn bench_all_algorithms_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("Hash Comparison");
    let size = 16384; // 16KB for comparison
    let data = generate_data(size);
    
    group.throughput(Throughput::Bytes(size as u64));
    
    group.bench_function("SHA2-224", |b| {
        b.iter(|| {
            let mut hasher = Sha224::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA2-256", |b| {
        b.iter(|| {
            let mut hasher = Sha256::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA2-384", |b| {
        b.iter(|| {
            let mut hasher = Sha384::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA2-512", |b| {
        b.iter(|| {
            let mut hasher = Sha512::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA3-224", |b| {
        b.iter(|| {
            let mut hasher = Sha3_224::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA3-256", |b| {
        b.iter(|| {
            let mut hasher = Sha3_256::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA3-384", |b| {
        b.iter(|| {
            let mut hasher = Sha3_384::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHA3-512", |b| {
        b.iter(|| {
            let mut hasher = Sha3_512::new();
            Digest::update(&mut hasher, black_box(&data));
            black_box(hasher.finalize())
        })
    });
    
    group.bench_function("SHAKE128", |b| {
        b.iter(|| {
            let mut hasher = Shake128::default();
            Update::update(&mut hasher, black_box(&data));
            let mut output = [0u8; 32];
            hasher.finalize_xof().read(&mut output);
            black_box(output)
        })
    });
    
    group.bench_function("SHAKE256", |b| {
        b.iter(|| {
            let mut hasher = Shake256::default();
            Update::update(&mut hasher, black_box(&data));
            let mut output = [0u8; 32];
            hasher.finalize_xof().read(&mut output);
            black_box(output)
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_sha2_224,
    bench_sha2_256,
    bench_sha2_384,
    bench_sha2_512,
    bench_sha3_224,
    bench_sha3_256,
    bench_sha3_384,
    bench_sha3_512,
    bench_shake128,
    bench_shake256,
    bench_all_algorithms_comparison
);

criterion_main!(benches);