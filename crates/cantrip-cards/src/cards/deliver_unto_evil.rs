use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// Whether `you` controls a Bolas planeswalker as the spell resolves (CR 608.2c): "if you control a Bolas planeswalker". Read at
/// resolution, not on cast.
fn you_control_a_bolas_planeswalker(g: &dyn Game, you: PlayerId) -> bool {
    g.state().battlefield().iter().any(|&id| g.controller(id) == you && g.chars(id).has_subtype(Subtype::Bolas) && g.chars(id).is(CardType::Planeswalker))
}

/// "Choose up to four target cards in your graveyard. If you control a Bolas planeswalker, return those cards to your hand. Otherwise,
/// an opponent chooses two of them. Leave the chosen cards in your graveyard and put the rest into your hand. Exile Deliver Unto Evil."
/// (CR 608.2b, 608.2c, 608.2d). The targets still legal are the cards; an opponent chooses two of them only if there are more than two
/// (`choose::opponent_chooses`). The spell exiles itself as it resolves.
fn return_all_or_opponent_keeps_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = targets::legal_objects(g, item);
    if you_control_a_bolas_planeswalker(g, you) {
        g.return_to_hand(&cards);
    } else {
        let kept = choose::opponent_chooses(g, you, item.object, Purpose::Keep, cards.clone(), 2)?;
        let rest: Vec<ObjectId> = cards.into_iter().filter(|card| !kept.contains(card)).collect();
        g.return_to_hand(&rest);
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to(4, targets::any_card_in_your_graveyard)], return_all_or_opponent_keeps_two),
    ..oracle::DELIVER_UNTO_EVIL
};
