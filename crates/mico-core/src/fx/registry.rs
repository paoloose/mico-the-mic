//! Maps stable processor type ids (as written in config files) to constructors.

use super::builtin::{Gain, Limiter};
use super::{Processor, ProcessorDescriptor};

type Ctor = fn() -> Box<dyn Processor>;

const ENTRIES: &[(&ProcessorDescriptor, Ctor)] = &[
    (&Gain::DESCRIPTOR, || Box::new(Gain::default())),
    (&Limiter::DESCRIPTOR, || Box::new(Limiter::default())),
];

/// Creates an unprepared processor of the given type.
pub fn create(type_id: &str) -> Option<Box<dyn Processor>> {
    ENTRIES
        .iter()
        .find(|(d, _)| d.type_id == type_id)
        .map(|(_, ctor)| ctor())
}

/// Descriptors of every registered processor type.
pub fn descriptors() -> impl Iterator<Item = &'static ProcessorDescriptor> {
    ENTRIES.iter().map(|(d, _)| *d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_descriptor_creates_matching_processor() {
        for d in descriptors() {
            let p = create(d.type_id).expect("registered");
            assert_eq!(p.descriptor().type_id, d.type_id);
            for param in d.params {
                assert_eq!(
                    p.param(param.id),
                    Some(param.default),
                    "{}.{}",
                    d.type_id,
                    param.key
                );
            }
        }
        assert!(create("nope").is_none());
    }
}
