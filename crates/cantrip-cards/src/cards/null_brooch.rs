use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}, {T}, Discard your hand: Counter target noncreature spell." (CR 602.1, 701.6): the ability costs {2}, tapping this, and
/// discarding the controller's whole hand, and counters a noncreature spell; the discard is paid as a cost, not an effect.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}").and(TAP).and(DISCARD_HAND),
            effects::counter_first_target,
            "{2}, {T}, Discard your hand: Counter target noncreature spell.",
        )
        .targets(&[targets::NONCREATURE_SPELL]),
    ],
    ..oracle::NULL_BROOCH
};
