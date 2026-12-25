use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, targets};
use cantrip_oracle as oracle;

fn you(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

fn attractions_visited(q: &dyn Query, _: &Asker, player: PlayerId) -> u32 {
    attractions::visited_this_turn(q.history(), player) as u32
}

/// "Destroy target creature and up to X other target creatures, where X is the number of Attractions you've visited this turn."
/// The spell has no {X} in its cost: X is counted as it is cast, when its targets are chosen (CR 107.3c, 601.2c). The creatures that
/// are still legal targets are destroyed together (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, TargetSpec::COUNTED)],
        effects::destroy_each_target,
    ),
    x_rule: Some(XRule::OfPlayer { players: you, value: attractions_visited }),
    ..oracle::BLACK_HOLE
};
