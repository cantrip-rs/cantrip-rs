use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Lethal damage dealt to creatures you control is determined by their power rather than their toughness."
    lethal_by_power: &[statics::creature_you_control],
    ..oracle::ZILORTHA_STRENGTH_INCARNATE
};
