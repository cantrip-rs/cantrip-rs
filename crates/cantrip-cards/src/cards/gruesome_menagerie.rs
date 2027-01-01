use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Choose a creature card with mana value 1 in your graveyard, then do the same for creature cards with mana value 2 and 3. Return
/// those cards to the battlefield." Chosen as the spell resolves, not targeted (CR 115.10a, 608.2d); a mana value no creature card
/// there has is passed over, and those chosen enter together under your control (CR 101.4, 110.2a).
fn return_one_of_each_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    for mana_value in 1..=3 {
        let cards: Vec<ObjectId> = g
            .state()
            .graveyard_cards(you)
            .into_iter()
            .filter(|&card| g.chars(card).is(CardType::Creature) && g.mana_value(card) == mana_value)
            .collect();
        let rule = select::creature_cards(select::exactly(1)).with(select::mana_value_exactly(mana_value));
        chosen.extend(choose::select_whether_or_not_it_can_enter(g, you, item.object, Purpose::PutOntoBattlefield, cards, rule)?.into_iter().map(|card| (card, you)));
    }
    g.put_all_onto_battlefield(&chosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_one_of_each_mana_value), ..oracle::GRUESOME_MENAGERIE };
