use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(Cost::sacrifice(1, filters::creature)),
        effects::target_player_loses_life::<1>,
        "{B}, Sacrifice a creature: Target player loses 1 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::GOLGARI_ROTWURM
};
