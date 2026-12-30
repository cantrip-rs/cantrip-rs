use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(TAP, effects::attached_creature_gets::<2, -2>, "{T}: Enchanted creature gets +2/-2 until end of turn.")],
    ..oracle::FLOWSTONE_EMBRACE
};
