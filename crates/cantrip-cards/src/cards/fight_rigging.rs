use cantrip_api::*;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{BEGINNING_OF_YOUR_COMBAT, THIS_ENTERS};
use cantrip_oracle as oracle;

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 5)
}

/// "If you control a creature with power 7 or greater" (CR 608.2c), counted as the ability resolves, after the counter.
fn you_control_a_creature_with_power_seven_or_greater(g: &mut dyn Game, you: PlayerId) -> bool {
    g.permanents_of(you).into_iter().any(|id| {
        let c = g.chars(id);
        c.is(CardType::Creature) && c.power.is_some_and(|power| power >= 7)
    })
}

/// "Put a +1/+1 counter on target creature you control. Then if you control a creature with power 7 or greater, you may play the
/// exiled card without paying its mana cost" (CR 122.1a, 608.2c, 118.9): the counter goes on only if the target is still legal, and
/// the "Then" is checked whether or not it was.
fn counter_then_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    if you_control_a_creature_with_power_seven_or_greater(g, item.controller) {
        play_exiled_card(g, item, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            counter_then_play,
            "At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if you control a creature with power 7 or greater, you may play the exiled card without paying its mana cost.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::FIGHT_RIGGING
};
