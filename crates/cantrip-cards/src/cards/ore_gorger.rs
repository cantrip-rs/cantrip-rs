use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a Spirit or Arcane spell, you may destroy target nonbasic land." (CR 603.2, 115.1, 701.8a). The target is chosen
/// when the trigger goes on the stack; the destruction is optional when it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        effects::may_destroy_first_target,
        "Whenever you cast a Spirit or Arcane spell, you may destroy target nonbasic land.",
    )
    .targets(&[targets::NONBASIC_LAND])],
    ..oracle::ORE_GORGER
};
