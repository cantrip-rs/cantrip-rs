use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "{3}, {T} or {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn" (CR 615.7, 602.2): one ability with a choice
/// of two costs, not two abilities: either is paid, never both (CR 602.2b, 601.2b). Granite Shard's shape.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, prevention::prevent_the_next_damage_to_first_target::<2>, "{3}, {T} or {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.")
        .pay_one_of(&[ExtraCost { text: "Pay {3}", cost: cost("{3}") }, ExtraCost { text: "Pay {W}", cost: cost("{W}") }])
        .targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::PEARL_SHARD
};
