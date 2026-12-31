use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Exile all creatures you control" (CR 701.13): together, the delayed ability carrying the creatures that were there, so that
/// it counts them, tokens among them (the rulings) and a commander that goes to the command zone afterwards.
fn exile_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.exile_all(&creatures);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &creatures,
    );
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal that many creature cards, put all creature cards revealed this
/// way onto the battlefield, then shuffle the rest of the revealed cards into your library" (CR 701.20, 701.24): the creature
/// cards enter together; the rest never left the library, so the shuffle is the library's own, and it happens with nothing
/// revealed too.
fn reveal_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let wanted = g.event_objects(item).len();
    let (found, _) = library::reveal_until_n(g, you, wanted, &|q, card| q.chars(card).is(CardType::Creature));
    let entering: Vec<(ObjectId, PlayerId)> = found.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_your_creatures),
    delayed: &[delayed_trigger(
        reveal_that_many,
        "At the beginning of the next end step, reveal cards from the top of your library until you reveal that many creature cards, put all creature cards revealed this way onto the battlefield, then shuffle the rest of the revealed cards into your library.",
    )],
    ..oracle::SYNTHETIC_DESTINY
};
