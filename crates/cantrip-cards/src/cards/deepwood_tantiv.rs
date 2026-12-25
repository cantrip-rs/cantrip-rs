use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, you gain 2 life." The becomes-blocked transition (CR 509.1h) is the trigger; the
/// shared `rampage::this_becomes_blocked` matches only the blocked-attacker event for this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::gain_life_amount::<2>,
        "Whenever this creature becomes blocked, you gain 2 life.",
    )],
    ..oracle::DEEPWOOD_TANTIV
};
