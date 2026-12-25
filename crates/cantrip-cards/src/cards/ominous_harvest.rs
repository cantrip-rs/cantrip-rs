use cantrip_api::*;
use cantrip_mechanics::{effects, gravestorm, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_draws_and_loses_life::<1, 1>),
    abilities: &[gravestorm::trigger("Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard from the battlefield this turn.)")],
    ..oracle::OMINOUS_HARVEST
};
