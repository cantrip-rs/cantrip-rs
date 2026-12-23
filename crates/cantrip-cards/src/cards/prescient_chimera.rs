use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::INSTANT_OR_SORCERY_YOU_CAST;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, scry 1" (CR 701.22a, 603.2): one scry for each such spell.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        effects::scry_one,
        "Whenever you cast an instant or sorcery spell, scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
    )],
    ..oracle::PRESCIENT_CHIMERA
};
