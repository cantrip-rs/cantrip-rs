use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    spell: spell(&[targets::ANY], effects::damage_first_target_x),
    ..oracle::FANNING_THE_FLAMES
};
