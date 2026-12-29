use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Roll two d10 and choose one result. Return a creature card from your graveyard to the battlefield with a number of +1/+1
/// counters on it equal to that result. Then each opponent loses X life and you gain X life, where X is the other result."
/// (CR 706.2, 608.2d, 122.6): the results are those after every modifier, and two equal ones leave nothing to choose. The card
/// is chosen as this resolves, not targeted, and enters with the counters. A result below zero is no counters and no life
/// (CR 107.1b).
fn endeavor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rolls = g.roll_dice(you, 10, 2);
    let &[first, second] = &rolls[..] else { return Ok(()) };
    let results = [first.result, second.result];
    let chosen = if results[0] == results[1] {
        0
    } else {
        let labels = results.iter().map(|&result| Label::DieResult { result, cost: None }).collect();
        usize::from(choose::one_of(g, you, item.object, labels)?)
    };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let rule = select::creature_cards(select::as_many_as_can(1));
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, rule)?.first() {
        g.put_onto_battlefield_with_counters(card, you, false, &[(CounterKind::PlusOne, results[chosen].max(0))])?;
    }
    g.end_sentence();
    let other = results[1 - chosen].max(0);
    g.each_opponent_loses_life(you, other);
    g.gain_life(you, other);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], endeavor), ..oracle::GRAVE_ENDEAVOR };
