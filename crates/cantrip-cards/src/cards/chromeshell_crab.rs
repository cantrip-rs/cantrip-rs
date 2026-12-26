use cantrip_api::*;
use cantrip_mechanics::{exchange, morph, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{U}")), "Morph {4}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        exchange::may_exchange_control_of_two_targets,
        "When this creature is turned face up, you may exchange control of target creature you control and target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::CHROMESHELL_CRAB
};
