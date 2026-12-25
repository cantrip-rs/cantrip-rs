use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::this_attacks),
        effects::untap_targets,
        "Whenever this creature attacks, untap another target creature you control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::TENTH_DISTRICT_VETERAN
};
