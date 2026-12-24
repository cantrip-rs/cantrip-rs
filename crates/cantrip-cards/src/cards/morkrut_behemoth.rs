use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature or pay {1}{B}" (CR 601.2b, 118.8): one of the two, chosen as the
/// spell is cast. Menace is printed on the card and comes from its keywords.
pub static CARD: CardDef = CardDef {
    additional_choice: &[
        ExtraCost { text: "Sacrifice a creature", cost: Cost::sacrifice(1, targets::filters::creature) },
        ExtraCost { text: "Pay {1}{B}", cost: Cost { mana: mana("{1}{B}"), ..Cost::NONE } },
    ],
    ..oracle::MORKRUT_BEHEMOTH
};
