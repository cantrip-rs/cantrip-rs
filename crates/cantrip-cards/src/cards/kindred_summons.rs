use cantrip_api::*;
use cantrip_mechanics::{chosen_type, library};
use cantrip_oracle as oracle;

/// "Choose a creature type. Reveal cards from the top of your library until you reveal X creature cards of the chosen type,
/// where X is the number of creatures you control of that type. Put those cards onto the battlefield, then shuffle the rest of
/// the revealed cards into your library." (CR 608.2d, 608.2h, 701.20a, 701.24): X is counted after the type is chosen, as
/// this resolves. A library with fewer such cards is revealed whole; the ones found enter together, and the library is
/// shuffled either way.
fn summons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let kind = chosen_type::creature_type_now(g, you, item.object)?;
    let wanted = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.has_subtype(kind)
        })
        .count();
    let (found, _) = library::reveal_until_n(g, you, wanted, &|q, card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) && chars.has_subtype(kind)
    });
    let entering: Vec<(ObjectId, PlayerId)> = found.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    g.end_sentence();
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], summons), ..oracle::KINDRED_SUMMONS };
