use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// One ability with a choice of two costs, not two abilities: either is paid, never both (CR 602.2b, 601.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_first_target::<1>, "{3}, {T} or {R}, {T}: This artifact deals 1 damage to any target.")
        .pay_one_of(&[ExtraCost { text: "Pay {3}", cost: cost("{3}") }, ExtraCost { text: "Pay {R}", cost: cost("{R}") }])
        .targets(&[targets::ANY])],
    ..oracle::GRANITE_SHARD
};
