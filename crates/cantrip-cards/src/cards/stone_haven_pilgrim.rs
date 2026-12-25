use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS, you_control_an_artifact_or_enchantment};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets_and_gains_lifelink::<1, 1>,
        "Whenever this creature attacks, if you control an artifact or enchantment, this creature gets +1/+1 and gains lifelink until end of turn.",
    )
    .condition(you_control_an_artifact_or_enchantment)],
    ..oracle::STONE_HAVEN_PILGRIM
};
