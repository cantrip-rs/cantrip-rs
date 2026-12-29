use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature dies, target player mills a card." (CR 700.4, 603.10a, 701.17a, 115.1). The trigger
/// sees this creature too as it dies, as Blood Artist does.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_OR_ANOTHER_CREATURE_DIES, effects::target_player_mills::<1>,
        "Whenever this creature or another creature dies, target player mills a card.")
        .targets(&[targets::PLAYER])],
    ..oracle::SELHOFF_OCCULTIST
};
