use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, mill a card." The reflexive "When you do" ability is chosen as it goes on the stack
/// (CR 603.12), and only if the mill happened.
fn mill_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_reflexive_trigger::<1>(g, item)
}

/// "If there are four or more creature cards in your graveyard" (CR 603.4): an intervening "if" of the reflexive ability, asked as
/// it would trigger and again as it resolves. Cards only, never tokens (CR 111.7).
fn four_or_more_creature_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 4
}

/// "Put a +1/+1 counter on target creature you control and it gains deathtouch until end of turn." Nothing at all if the target is
/// no longer legal as it resolves (CR 608.2b).
fn counter_and_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        mill_a_card,
        "At the beginning of combat on your turn, mill a card. When you do, if there are four or more creature cards in your graveyard, put a +1/+1 counter on target creature you control and it gains deathtouch until end of turn.",
    )],
    delayed: &[delayed_trigger(
        counter_and_deathtouch,
        "When you do, if there are four or more creature cards in your graveyard, put a +1/+1 counter on target creature you control and it gains deathtouch until end of turn.",
    )
    .condition(four_or_more_creature_cards_in_your_graveyard)
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SIGIL_OF_MYRKUL
};
