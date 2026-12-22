use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

/// "You gain 20 life." Suspend 10 (CR 702.62a): for {W}, and cast for free after ten upkeeps.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_amount::<20>),
    abilities: &[suspend::ability(mana("{W}"), "Suspend 10\u{2014}{W}")],
    suspend: Some(SuspendDef { count: 10, cost: mana("{W}") }),
    ..oracle::HEROES_REMEMBERED
};
