use cantrip_api::*;
use cantrip_mechanics::{battlefront, goad, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        goad::goad_targets,
        "Battlefront \u{2014} Whenever this creature attacks, goad up to X target creatures, where X is the number of opponents you attacked this turn.",
    )
    .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
    .counted_by(|q, asker| battlefront::opponents_attacked_this_turn(q, asker.controller))],
    ..oracle::GALVANIZING_TENOR
};
