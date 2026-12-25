use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const BECOME_COPY: Question =
    Question::new("Copy", "become a copy of that creature until end of turn?", "It loses this ability for the rest of the turn", "Become a copy", "Keep current form");

/// "You may have this creature become a copy of that creature until end of turn" (CR 707.2, 608.2d): the creature that entered, as it
/// last was if it has left (CR 608.2h). It is not targeted.
fn may_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entered) = item.subject else { return Ok(()) };
    copy::this_may_become_a_copy_of(g, item, entered, |copied| copied, Duration::EndOfTurn, &BECOME_COPY).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        may_become_a_copy,
        "Whenever another creature you control enters, you may have this creature become a copy of that creature until end of turn.",
    )],
    ..oracle::RENEGADE_DOPPELGANGER
};
