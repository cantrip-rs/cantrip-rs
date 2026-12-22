use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Creatures you control are Slivers in addition to their other creature types." (CR 205.1b, 613.1d, layer 4): the creatures on the
/// battlefield under its controller's control and nothing else of theirs; the type is a word of its text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Type,
        statics::your_creatures,
        statics::also_a::<{ lands::sub(Subtype::Sliver) }>,
        "Creatures you control are Slivers in addition to their other creature types.",
    )],
    ..oracle::HIVESTONE
};
