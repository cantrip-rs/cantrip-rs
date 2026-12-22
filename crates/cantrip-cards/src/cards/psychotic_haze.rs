use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_and_player::<1>),
    madness: Some(mana("{1}{B}")),
    ..oracle::PSYCHOTIC_HAZE
};
