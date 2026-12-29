use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering::of_subtype, targets};
use cantrip_oracle as oracle;

/// "{B}, Sacrifice a Cleric: Target player loses 2 life and you gain 2 life" (CR 119.3, 608.2b): any Cleric permanent you control may be
/// sacrificed, this creature too (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(sacrifice(1, of_subtype::<{ lands::sub(Subtype::Cleric) }>)),
        effects::target_player_loses_n_life_you_gain_n::<2>,
        "{B}, Sacrifice a Cleric: Target player loses 2 life and you gain 2 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CABAL_ARCHON
};
