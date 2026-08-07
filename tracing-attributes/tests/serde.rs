use std::fmt;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use tracing::{
    field::{Field, SerdeValue, Visit},
    span::{Attributes, Id},
    Event, Subscriber,
};
use tracing_attributes::instrument;
use tracing_subscriber::{
    layer::{Context, SubscriberExt},
    registry::LookupSpan,
    Layer,
};

#[instrument(skip_all, fields(@arg, alias = @arg), ret(Serde))]
fn serde_fields_and_return(arg: Vec<u64>) -> Vec<u64> {
    arg
}

#[instrument(skip_all, err(Serde))]
fn serde_error() -> Result<(), Vec<u64>> {
    Err(vec![1, 2, 3])
}

#[derive(Clone)]
struct SerdeLayer {
    span_values: Arc<AtomicUsize>,
    event_values: Arc<AtomicUsize>,
}

impl<S> Layer<S> for SerdeLayer
where
    S: Subscriber + for<'lookup> LookupSpan<'lookup>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, _id: &Id, _ctx: Context<'_, S>) {
        attrs.record(&mut SerdeVisitor(&self.span_values));
    }

    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        event.record(&mut SerdeVisitor(&self.event_values));
    }
}

struct SerdeVisitor<'a>(&'a AtomicUsize);

impl Visit for SerdeVisitor<'_> {
    fn record_serde(&mut self, _field: &Field, _value: &SerdeValue<'_>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn record_debug(&mut self, field: &Field, _value: &dyn fmt::Debug) {
        panic!("field `{}` was recorded with Debug", field.name());
    }
}

#[test]
fn fields_return_and_error_use_serde() {
    let span_values = Arc::new(AtomicUsize::new(0));
    let event_values = Arc::new(AtomicUsize::new(0));
    let layer = SerdeLayer {
        span_values: span_values.clone(),
        event_values: event_values.clone(),
    };
    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        assert_eq!(serde_fields_and_return(vec![1, 2, 3]), vec![1, 2, 3]);
        assert_eq!(serde_error(), Err(vec![1, 2, 3]));
    });

    assert_eq!(span_values.load(Ordering::SeqCst), 2);
    assert_eq!(event_values.load(Ordering::SeqCst), 2);
}
