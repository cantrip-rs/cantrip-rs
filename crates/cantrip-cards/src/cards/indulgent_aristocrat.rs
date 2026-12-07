use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{2}, Sacrifice a creature: Put a +1/+1 counter on each Vampire you control." The sacrificed creature may be the
/// Aristocrat itself (CR 701.21a); the shared effect reads Vampire through this ability's words (CR 612.2) and puts the
/// counters on the Vampires its controller controls as it resolves (CR 205.3, 122.1).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(sacrifice(1, targets::filters::creature)),
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
        "{2}, Sacrifice a creature: Put a +1/+1 counter on each Vampire you control.",
    )],
    ..oracle::INDULGENT_ARISTOCRAT
};
