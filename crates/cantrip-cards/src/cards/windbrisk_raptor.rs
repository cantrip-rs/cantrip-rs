use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::attacking_creatures_you_control,
        statics::have_lifelink,
        "Attacking creatures you control have lifelink.",
    )],
    ..oracle::WINDBRISK_RAPTOR
};
