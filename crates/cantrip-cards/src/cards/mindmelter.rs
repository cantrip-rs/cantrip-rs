use cantrip_api::*;
use cantrip_mechanics::{devoid, first_target_exiles_from_hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{3}{C}"),
        first_target_exiles_from_hand::<1>,
        "{3}{C}: Target opponent exiles a card from their hand. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::MINDMELTER
};
