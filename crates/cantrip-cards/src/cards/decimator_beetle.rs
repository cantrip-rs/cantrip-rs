use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ATTACKS_SUBJECT, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Remove a -1/-1 counter from target creature you control and put a -1/-1 counter on up to one target creature defending player
/// controls" (CR 122.1, 608.2b): each part does what it can. The first target loses a counter if it has one; the second, if one was
/// chosen and is still legal, gets one whether or not the first gave one up. One sentence, one instruction: no player acts between the two. The trigger is about
/// the attacking creature, which "defending player" is read from (CR 508.5).
fn remove_minus_one_then_put_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (mine, theirs) = (targets::object(g, item, 0), targets::object(g, item, 1));
    instruction(g, |g| {
        if let Some(mine) = mine {
            g.remove_counters(mine, CounterKind::MinusOne, 1);
        }
        if let Some(theirs) = theirs {
            g.add_counters(theirs, CounterKind::MinusOne, 1);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::minus_one_counters_on_target::<1>,
            "When this creature enters, put a -1/-1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            THIS_ATTACKS_SUBJECT,
            remove_minus_one_then_put_minus_one,
            "Whenever this creature attacks, remove a -1/-1 counter from target creature you control and put a -1/-1 counter on up to one target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_DEFENDING_PLAYER_CONTROLS.optional()]),
    ],
    ..oracle::DECIMATOR_BEETLE
};
