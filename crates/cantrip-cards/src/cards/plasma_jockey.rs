use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::first_target_cant_block_this_turn, "Whenever this creature attacks, target creature an opponent controls can't block this turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ways: &[blitz::way(mana("{2}{R}"), "Blitz {2}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::PLASMA_JOCKEY
};
