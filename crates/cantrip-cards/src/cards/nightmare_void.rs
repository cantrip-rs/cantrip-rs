use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, hand::first_target_discards_a_card_you_choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], first_target_discards_a_card_you_choose),
    replacements: &[dredge::<2>()],
    ..oracle::NIGHTMARE_VOID
};
