use cantrip_api::*;
use cantrip_mechanics::{choose, chosen_type, foretell, select};
use cantrip_oracle as oracle;

/// "Choose a creature type. Return up to two creature cards of that type from your graveyard to the battlefield. If this spell was
/// foretold, return all creature cards of that type from your graveyard to the battlefield instead." (CR 608.2d, 702.143c): nothing is
/// targeted; the type, then the cards, are chosen as it resolves, and they enter at once.
fn voyage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let kind = chosen_type::creature_type_now(g, you, item.object)?;
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Creature) && chars.has_subtype(kind)
        })
        .collect();
    let returned = if foretell::was_foretold(g, item.object) {
        cards
    } else {
        choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::cards(select::up_to(2)).called("creature card"))?
    };
    let returned: Vec<(ObjectId, PlayerId)> = returned.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&returned)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], voyage),
    foretell: Some(mana("{5}{B}{B}")),
    abilities: &[foretell::ABILITY],
    ..oracle::HAUNTING_VOYAGE
};
