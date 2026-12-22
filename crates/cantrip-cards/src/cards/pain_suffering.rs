use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Pain: "Target player discards a card."
pub static PAIN: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<1>),
    ..oracle::PAIN
};

/// Suffering: "Destroy target land."
pub static SUFFERING: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target),
    ..oracle::SUFFERING
};

pub static CARD: CardDef = CardDef {
    split: Some((&PAIN, &SUFFERING)),
    ..oracle::PAIN_SUFFERING
};

pub static EXTRA: &[&CardDef] = &[&PAIN, &SUFFERING];
