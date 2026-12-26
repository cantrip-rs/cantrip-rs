use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::this_gains_indestructible,
        "Landfall \u{2014} Whenever a land you control enters, this creature gains indestructible until end of turn. (Damage and effects that say \"destroy\" don't destroy it.)",
    )],
    ..oracle::DREADWURM
};
