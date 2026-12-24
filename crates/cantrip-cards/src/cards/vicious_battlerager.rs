use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{self, THIS_ENTERS}};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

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
            when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
            that_creatures_controller_loses_5_life,
            "Spiked Retribution — Whenever this creature becomes blocked by a creature, that creature's controller loses 5 life.",
        ),
    ],
    ..oracle::VICIOUS_BATTLERAGER
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
