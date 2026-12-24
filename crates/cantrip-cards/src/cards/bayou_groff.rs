use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature or pay {3}" (CR 601.2b, 118.8): one of the two, chosen as the
/// spell is cast.
pub static CARD: CardDef = CardDef {
    additional_choice: &[
        ExtraCost { text: "Sacrifice a creature", cost: Cost::sacrifice(1, targets::filters::creature) },
        ExtraCost { text: "Pay {3}", cost: Cost { mana: mana("{3}"), ..Cost::NONE } },
    ],
    ..oracle::BAYOU_GROFF
};
