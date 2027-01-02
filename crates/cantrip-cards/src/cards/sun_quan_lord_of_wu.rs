use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creatures you control have horsemanship." (CR 613.1f, 702.31), Sun Quan itself among them (the ruling).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_horsemanship, "Creatures you control have horsemanship.")],
    ..oracle::SUN_QUAN_LORD_OF_WU
};
