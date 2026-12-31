use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."), suspend::ability(mana("{G}"), "Suspend 2\u{2014}{G}")],
    suspend: Some(SuspendDef { count: 2, cost: mana("{G}") }),
    ..oracle::RIFT_SOWER
};
