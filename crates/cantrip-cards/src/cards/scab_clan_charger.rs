use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{1}{G}"),
        effects::target_creature_gets::<2, 4>,
        "Bloodrush \u{2014} {1}{G}, Discard this card: Target attacking creature gets +2/+4 until end of turn.",
    )],
    ..oracle::SCAB_CLAN_CHARGER
};
