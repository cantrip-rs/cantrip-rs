use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// One ability with a choice of two costs, not two abilities: either is paid, never both (CR 602.2b, 601.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::return_target_to_hand_unless_its_controller_pays::<0>,
        "{3}, {T} or {U}, {T}: Return target creature to its owner's hand unless its controller pays {1}.",
    )
    .pay_one_of(&[ExtraCost { text: "Pay {3}", cost: cost("{3}") }, ExtraCost { text: "Pay {U}", cost: cost("{U}") }])
    .targets(&[targets::CREATURE])],
    ..oracle::CRYSTAL_SHARD
};
