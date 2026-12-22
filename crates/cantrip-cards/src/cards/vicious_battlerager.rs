use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Whenever this creature becomes blocked by a creature" (CR 509.3d): once for each creature blocking it, the trigger about that
/// creature.
fn this_becomes_blocked_by_a_creature(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. } if *attacker == source => Fired::about(Target::Object(*blocker)),
        _ => None,
    }
}

/// "That creature's controller loses 5 life" (CR 119.3, 608.2h): its controller as this resolves, or its last one if it has left.
fn that_creatures_controller_loses_5_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.lose_life(g.controller(creature), 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::take_the_initiative, "When this creature enters, you take the initiative."),
        triggered(
            when(EventMask::BLOCKS, this_becomes_blocked_by_a_creature),
            that_creatures_controller_loses_5_life,
            "Spiked Retribution — Whenever this creature becomes blocked by a creature, that creature's controller loses 5 life.",
        ),
    ],
    ..oracle::VICIOUS_BATTLERAGER
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
