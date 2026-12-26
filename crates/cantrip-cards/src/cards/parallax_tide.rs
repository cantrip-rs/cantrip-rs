use cantrip_api::*;
use cantrip_mechanics::{effects, fading, targets, triggers};
use cantrip_oracle as oracle;

/// Fading 5 (CR 702.32a), "Remove a fade counter from this enchantment: Exile target land" (CR 602.2, 118.3), and "When
/// this enchantment leaves the battlefield, each player returns to the battlefield all cards they own exiled with it"
/// (CR 610.3a, 607.2a).
pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<5>),
    abilities: &[
        ability(remove_counters(CounterKind::Fade, 1), effects::exile_first_target_with_this, "Remove a fade counter from this enchantment: Exile target land.")
            .targets(&[targets::LAND]),
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Parallax Tide. If you can't, sacrifice it."),
        triggered(triggers::THIS_LEAVES, effects::return_exiled_to_battlefield, "When this enchantment leaves the battlefield, each player returns to the battlefield all cards they own exiled with it."),
    ],
    ..oracle::PARALLAX_TIDE
};
