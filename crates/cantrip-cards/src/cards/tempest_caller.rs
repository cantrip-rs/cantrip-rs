use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_all_creatures_target_player_controls,
        "When this creature enters, tap all creatures target opponent controls.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::TEMPEST_CALLER
};
