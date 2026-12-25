use cantrip_api::*;
use cantrip_mechanics::{delayed, library};
use cantrip_oracle as oracle;

/// "Exile all nontoken creatures you control, then roll a d20. 1—9 | Return those cards to the battlefield under their owner's control
/// at the beginning of the next end step. 10—20 | Return those cards to the battlefield under their owner's control, then exile them
/// again. Return those cards ... at the beginning of the next end step." (CR 706.3, 603.7c): a card that could not return the first
/// time is still in exile and still one of those cards.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) == you && !g.obj(id).token && g.chars(id).is(CardType::Creature))
        .collect();
    let mut cards = g.exile_all(&creatures);
    match g.roll_die(you, 20).result {
        1..=9 => {}
        10..=20 => {
            let entering: Vec<(ObjectId, PlayerId)> = library::still_exiled(g, &cards).into_iter().map(|card| (card, g.obj(card).owner)).collect();
            let entered = g.put_all_onto_battlefield(&entering)?;
            cards = library::still_exiled(g, &cards);
            cards.extend(g.exile_all(&entered));
        }
        _ => return Ok(()),
    }
    if !cards.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &cards);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[delayed_trigger(
        delayed::return_exiled_to_battlefield,
        "Return those cards to the battlefield under their owner's control at the beginning of the next end step.",
    )],
    ..oracle::LAEZELS_ACROBATICS
};
