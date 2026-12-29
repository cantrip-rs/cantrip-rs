use cantrip_api::*;
use cantrip_mechanics::{delayed, effects};
use cantrip_oracle as oracle;

/// "Return each creature card with mana value X or less from your graveyard to the battlefield. Exile those creatures at the
/// beginning of your next upkeep. Exile Rally the Ancestors." (CR 202.3e, 603.7c, 608.2c): the cards there as this resolves,
/// an {X} in their cost counting 0, enter together. "Those creatures" are the permanents that did, so one that has left by
/// that upkeep is a new object and is left alone.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.mana_value(card) <= item.x)
        .map(|card| (card, you))
        .collect();
    let entered = g.put_all_onto_battlefield(&cards)?;
    g.end_sentence();
    delayed::at_your_next_upkeep_about(g, item, 0, &entered);
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile those creatures at the beginning of your next upkeep.")],
    ..oracle::RALLY_THE_ANCESTORS
};
