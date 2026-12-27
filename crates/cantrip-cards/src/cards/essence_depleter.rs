use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "{1}{C}: Target opponent loses 1 life and you gain 1 life." (CR 702.114a devoid; the drain is `target_player_loses_n_life_you_gain_n`, the
/// same one Duskwielder's boast uses.)
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{1}{C}"),
        effects::target_player_loses_n_life_you_gain_n::<1>,
        "{1}{C}: Target opponent loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ESSENCE_DEPLETER
};
