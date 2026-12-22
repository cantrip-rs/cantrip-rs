use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target attacking or blocking creature." (CR 701.8a).
pub static FARM: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::destroy_first_target),
    ..oracle::FARM
};

/// "Draw two cards, then discard two cards." (CR 121.1, 701.9a). Aftermath (CR 702.127): cast only from a graveyard, then exiled.
pub static MARKET: CardDef = CardDef {
    spell: spell(&[], effects::draw_then_discard::<2, 2>),
    ..oracle::MARKET
};

pub static CARD: CardDef = CardDef {
    split: Some((&FARM, &MARKET)),
    ..oracle::FARM_MARKET
};

pub static EXTRA: &[&CardDef] = &[&FARM, &MARKET];
