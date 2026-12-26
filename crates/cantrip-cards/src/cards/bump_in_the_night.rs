use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses 3 life." (CR 119.3, 608.2b): the chosen opponent loses 3 life.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_loses_life::<3>),
    ways: &[flashback::way(cost("{5}{R}"), "Flashback {5}{R}")],
    ..oracle::BUMP_IN_THE_NIGHT
};
