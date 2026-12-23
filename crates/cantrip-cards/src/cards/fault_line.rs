use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::x_damage_to_each_creature_without_flying_and_each_player),
    ..oracle::FAULT_LINE
};
