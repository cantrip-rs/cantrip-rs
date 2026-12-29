use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature or pay {4}" (CR 601.2b, 118.8, 701.21a): one of the two,
/// chosen as it is cast. "Destroy target creature" (CR 701.8a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    additional_choice: &[
        ExtraCost { text: "Sacrifice a creature", cost: Cost::sacrifice(1, targets::filters::creature) },
        ExtraCost { text: "Pay {4}", cost: Cost { mana: mana("{4}"), ..Cost::NONE } },
    ],
    ..oracle::LASH_OF_THE_BALROG
};
