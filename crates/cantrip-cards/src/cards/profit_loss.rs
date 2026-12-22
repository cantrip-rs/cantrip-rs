use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+1 until end of turn." (CR 611.2c).
pub static PROFIT: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<1, 1>),
    ..oracle::PROFIT
};

/// "Creatures your opponents control get -1/-1 until end of turn." (CR 611.2c).
pub static LOSS: CardDef = CardDef {
    spell: spell(&[], effects::creatures_your_opponents_control_get::<-1, -1>),
    ..oracle::LOSS
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&PROFIT, &LOSS)),
    fuse: true,
    ..oracle::PROFIT_LOSS
};

pub static EXTRA: &[&CardDef] = &[&PROFIT, &LOSS];
