use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B/G}{B/G}: Exile target card from a graveyard. You gain 1 life." (CR 701.13, 119.3, 608.2b): the life is gained when the
/// ability resolves with its target still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B/G}{B/G}"),
        effects::exile_target_card_and_gain_life::<1>,
        "{B/G}{B/G}: Exile target card from a graveyard. You gain 1 life.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::CREAKWOOD_GHOUL
};
