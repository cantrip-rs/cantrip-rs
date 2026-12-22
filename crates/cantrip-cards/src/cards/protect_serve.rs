use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+4 until end of turn." (CR 611.2a).
pub static PROTECT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 4>),
    ..oracle::PROTECT
};

/// "Target creature gets -6/-0 until end of turn." (CR 611.2a).
pub static SERVE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-6, 0>),
    ..oracle::SERVE
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&PROTECT, &SERVE)),
    fuse: true,
    ..oracle::PROTECT_SERVE
};

pub static EXTRA: &[&CardDef] = &[&PROTECT, &SERVE];
