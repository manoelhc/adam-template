use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::{
    trace::{self, RandomIdGenerator, Sampler},
    Resource,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn init_telemetry(service_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Create resource with service name
    let resource = Resource::default().merge(&Resource::new(vec![opentelemetry::KeyValue::new(
        "service.name",
        service_name.to_string(),
    )]));

    // Create tracer provider using the builder pattern
    let tracer_provider = trace::TracerProvider::builder()
        .with_resource(resource)
        .with_sampler(Sampler::AlwaysOn)
        .with_id_generator(RandomIdGenerator::default())
        .with_batch_exporter(
            opentelemetry_otlp::SpanExporter::builder()
                .with_tonic()
                .build()?,
            opentelemetry_sdk::runtime::Tokio,
        )
        .build();

    // Create tracer
    let tracer = tracer_provider.tracer(service_name.to_string());

    // Create telemetry layer
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    // Initialize tracing subscriber with multiple layers
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().json())
        .with(telemetry)
        .init();

    Ok(())
}

pub fn shutdown_telemetry() {
    opentelemetry::global::shutdown_tracer_provider();
}
