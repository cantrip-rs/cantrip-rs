use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, you gain 1 life." (CR 509.1h, 603.2, 119.3): the transition, once however many
/// creatures block it (`rampage::this_becomes_blocked`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::gain_life_amount::<1>,
        "Whenever this creature becomes blocked, you gain 1 life.",
    )],
    ..oracle::SACRED_PREY
};
