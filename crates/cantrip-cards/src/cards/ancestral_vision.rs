use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::first_target_player_draws::<3>),
    // It has no mana cost, so suspend (CR 702.62a) and the free cast at the last upkeep are its only way to be cast.
    abilities: &[suspend::ability(mana("{U}"), "Suspend 4\u{2014}{U}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{U}") }),
    ..oracle::ANCESTRAL_VISION
};
