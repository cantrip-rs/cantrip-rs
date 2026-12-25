use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}"),
        effects::tap_all_creatures_target_player_controls,
        "{8}: Tap all creatures target player controls.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DAWNGLARE_INVOKER
};
