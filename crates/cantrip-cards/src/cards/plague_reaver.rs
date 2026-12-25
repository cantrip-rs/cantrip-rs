use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, sacrifice each other creature you control" (CR 701.21a): the creatures you control as the
/// trigger resolves, except this one; all sacrificed together.
fn sacrifice_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&p| p != item.object && g.chars(p).is(CardType::Creature)).collect();
    g.sacrifice(item.controller, &others);
    Ok(())
}

/// "Choose target opponent. Return this creature to the battlefield under that player's control at the beginning of their next upkeep."
/// (CR 603.7): the sacrifice paid the cost, so the ability finds the card where that put it (CR 400.7j). The delayed ability carries the
/// opponent as its subject and the card as its object.
fn return_under_that_players_control_at_their_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = g.found_all_after_move(item.object);
    g.delayed_trigger_with(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(opponent) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::Player(opponent),
        &cards,
    );
    Ok(())
}

/// The delayed ability (CR 603.7c, 110.2a): the card enters under the chosen opponent's control, if it is still the card it was when the
/// ability was set up (CR 400.7).
fn return_under_that_players_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(opponent) = item.subject else { return Ok(()) };
    let entering: Vec<(ObjectId, PlayerId)> = g.event_objects(item).iter().filter(|&&card| is_live(g, card)).map(|&card| (card, opponent)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            sacrifice_each_other_creature,
            "At the beginning of your end step, sacrifice each other creature you control.",
        ),
        ability(
            discard_cards(2).and(SACRIFICE_THIS),
            return_under_that_players_control_at_their_next_upkeep,
            "Discard two cards, Sacrifice this creature: Choose target opponent. Return this creature to the battlefield under that player's control at the beginning of their next upkeep.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    delayed: &[delayed_trigger(
        return_under_that_players_control,
        "Return this creature to the battlefield under that player's control at the beginning of their next upkeep.",
    )],
    ..oracle::PLAGUE_REAVER
};
