use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{affinity, effects};
use cantrip_oracle as oracle;

/// "For each player, ... up to one target creature that player controls" (CR 601.2c, 115.1).
const FOR_EACH_PLAYER: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.between(0, TargetSpec::EACH_PLAYER).labelled("Creature {player} controls to destroy");

/// "... destroy up to one target creature that player controls. If a creature you controlled was destroyed this way, put two +1/+1
/// counters on this Vehicle." The targets still legal are destroyed together (CR 608.2b, 701.8); only a creature that was destroyed
/// counts (an indestructible one stays), and whose it was is read before it dies (CR 608.2h).
fn destroy_for_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    let yours: Vec<ObjectId> = objects.iter().copied().filter(|&o| g.controller(o) == item.controller).collect();
    let destroyed = g.destroy_all(&objects);
    g.end_sentence();
    if yours.iter().any(|o| destroyed.permanents().contains(o)) {
        effects::two_plus_one_counters_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[
        triggered(
            THIS_ENTERS,
            destroy_for_each_player,
            "When this Vehicle enters, for each player, destroy up to one target creature that player controls. If a creature you controlled was destroyed this way, put two +1/+1 counters on this Vehicle.",
        )
        .targets(&[FOR_EACH_PLAYER]),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::DEMONIC_JUNKER
};
