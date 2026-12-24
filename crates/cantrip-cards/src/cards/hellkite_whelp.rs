use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS_SUBJECT, effects::damage_first_target::<1>, "Whenever this creature attacks, it deals 1 damage to target creature defending player controls.")
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::HELLKITE_WHELP
};
