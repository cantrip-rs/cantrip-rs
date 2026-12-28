use cantrip_api::*;
use cantrip_mechanics::{library, sacrifice_one_of};
use cantrip_oracle as oracle;

/// "Sacrifice X Zombies, then reveal cards from the top of your library until you reveal a number of Zombie creature cards equal
/// to the number of Zombies sacrificed this way. Put those cards onto the battlefield and the rest on the bottom of your library in
/// a random order." (CR 107.3a, 701.21a, 701.20a, 101.4): "Zombie" is read through the spell's words (CR 612), a permanent of any
/// card type being a Zombie to sacrifice. With fewer than X, all of them go. The found creatures enter together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).has_subtype(zombie)).collect();
    let sacrificed = sacrifice_one_of(g, you, item.object, item.x, eligible)?;
    g.end_sentence();
    let count = sacrificed.permanents().len();
    let (found, rest) = library::reveal_until_n(g, you, count, &|q, card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) && chars.has_subtype(zombie)
    });
    g.put_all_onto_battlefield(&found.into_iter().map(|card| (card, you)).collect::<Vec<_>>())?;
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EMPTY_THE_LABORATORY };
