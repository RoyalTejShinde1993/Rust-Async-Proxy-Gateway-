mod dpdk;
mod ebpf;
mod quic;
mod http3;
mod clustering;
mod zero_copy;
mod runtime;

use dpdk::dpdk_runtime::DPDKRuntime;
use dpdk::rx_tx_queues::{rx_queue_polling, tx_queue_flush};
use dpdk::zero_copy_buffers::ZeroCopyBuffer;

use ebpf::kernel_tracing::{attach_kprobes, tcp_latency_trace};
use ebpf::network_metrics::collect_metrics;

use http3::http3_gateway::initialize_http3;
use http3::l7_router::route_requests;

use clustering::cluster_manager::initialize_cluster;
use clustering::service_discovery::discover_services;
use clustering::failover::regional_failover;

use zero_copy::async_pipeline::pipeline;
use zero_copy::lockfree_ring::initialize_ring;

use runtime::async_runtime::initialize_runtime;

#[tokio::main]
async fn main() {

    println!("====================================");
    println!(" NextGen Async Gateway Starting");
    println!("====================================");

    initialize_runtime();

    DPDKRuntime::initialize();

    rx_queue_polling();
    tx_queue_flush();

    ZeroCopyBuffer::allocate();

    attach_kprobes();
    tcp_latency_trace();

    collect_metrics();

    initialize_http3();

    route_requests();

    initialize_cluster();

    discover_services();

    regional_failover();

    pipeline();

    initialize_ring();

    println!("====================================");
    println!(" Gateway Runtime Fully Initialized");
    println!("====================================");
}