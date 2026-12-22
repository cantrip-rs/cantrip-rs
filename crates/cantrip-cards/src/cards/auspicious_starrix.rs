use cantrip_api::*;
use cantrip_mechanics::{library, mutate, targets};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile X permanent cards, where X is the number of times this creature has mutated.
/// Put those permanent cards onto the battlefield" (CR 701.13a, 110.2a): the walk goes on from where the last permanent card was found,
/// lands among them, and those found enter together. A library with fewer is exiled whole, and the cards that are not permanent cards
/// stay in exile.
fn exile_until_x_permanent_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = mutate::times_mutated(&*g, item.object);
    let mut found: Vec<(ObjectId, PlayerId)> = Vec::new();
    for _ in 0..x {
        let (_, card) = library::exile_until(g, you, None, &|q, card| targets::is_permanent_card(&q.chars(card)));
        let Some(card) = card else { break };
        found.push((card, you));
    }
    g.put_all_onto_battlefield(&found)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{5}{G}"), "Mutate {5}{G}")],
    abilities: &[triggered(
        mutate::THIS_MUTATES,
        exile_until_x_permanent_cards,
        "Whenever this creature mutates, exile cards from the top of your library until you exile X permanent cards, where X is the number of times this creature has mutated. Put those permanent cards onto the battlefield.",
    )],
    ..oracle::AUSPICIOUS_STARRIX
};
