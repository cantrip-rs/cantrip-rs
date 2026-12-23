use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED, mana::enchanted_permanent_tapped_for_mana),
        mana::enchanted_lands_controller_adds_green,
        "Whenever enchanted land is tapped for mana, its controller adds an additional {G}.",
    ).mana_ability(TriggeredMana::One(Mana::G))],
    enchant: Some(targets::LAND),
    ..oracle::WILD_GROWTH
};
