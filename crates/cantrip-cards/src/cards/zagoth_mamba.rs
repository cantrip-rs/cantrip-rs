use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(mutate::THIS_MUTATES, effects::target_creature_gets::<-2, -2>, "Whenever this creature mutates, target creature an opponent controls gets -2/-2 until end of turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::ZAGOTH_MAMBA
};
