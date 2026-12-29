use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, tap an untapped artifact you control or pay {1}. Counter target spell."
/// (CR 601.2b, 118.8, 701.6a): which of the two is chosen as the spell is cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    additional_choice: &[
        ExtraCost { text: "Tap an untapped artifact you control", cost: Cost::tap_untapped(1, filters::artifact) },
        ExtraCost { text: "Pay {1}", cost: Cost::mana(mana("{1}")) },
    ],
    ..oracle::DISRUPTION_PROTOCOL
};
