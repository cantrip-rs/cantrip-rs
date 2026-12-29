use cantrip_api::*;
use cantrip_mechanics::{library, same_name, select, suspend, targets};
use cantrip_oracle as oracle;

/// The cards found: for each tapped nonland permanent `opponent` controls, up to one card of their library with its name, not
/// found for another already (CR 701.23a, 701.23b). The library is looked through once at least; a later permanent whose name no
/// card left there has asks nothing more.
fn find_the_namesakes(g: &mut dyn Game, item: &StackItem, opponent: PlayerId) -> Result<Vec<ObjectId>, Suspend> {
    let mut permanents = g.permanents_of(opponent);
    permanents.retain(|&id| g.obj(id).tapped && !g.chars(id).is(CardType::Land));
    // A namesake below the cards searched instead of the whole library (CR 701.23f) asks nothing.
    let shown = library::searched_portion(g, item.controller, opponent);
    let mut found: Vec<ObjectId> = Vec::new();
    for (nth, permanent) in permanents.into_iter().enumerate() {
        let namesakes: Vec<ObjectId> = shown.iter().copied().filter(|&card| !found.contains(&card) && same_name(g, card, permanent)).collect();
        if nth == 0 || !namesakes.is_empty() {
            let rule = Selection::listed(select::up_to(1), &shown, namesakes);
            found.extend(library::search(g, item.controller, opponent, item.object, SearchDestination::Battlefield, rule)?);
        }
    }
    Ok(found)
}

/// "For each tapped nonland permanent target opponent controls, search that player's library for a card with the same name as
/// that permanent. Put those cards onto the battlefield under your control, then that player shuffles." (CR 701.23, 201.2a,
/// 110.2a): the cards enter together once all are found.
fn dichotomancy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let found = find_the_namesakes(g, item, opponent)?;
    g.put_all_onto_battlefield(&found.into_iter().map(|card| (card, item.controller)).collect::<Vec<_>>())?;
    g.end_sentence();
    g.shuffle(opponent);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], dichotomancy),
    abilities: &[suspend::ability(mana("{1}{U}{U}"), "Suspend 3\u{2014}{1}{U}{U}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{U}{U}") }),
    ..oracle::DICHOTOMANCY
};
