use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::may_damage_first_target::<1>,
        "Whenever this creature becomes blocked, you may have it deal 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::KARPLUSAN_WOLVERINE
};
