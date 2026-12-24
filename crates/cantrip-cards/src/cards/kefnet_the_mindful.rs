use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "You have seven or more cards in hand": the hand of Kefnet's controller as it is now.
fn seven_cards_in_hand(q: &dyn Query, this: ObjectId) -> bool {
    cards_in_hand(q, q.controller(this)) >= 7
}

/// "Kefnet can't attack ... unless you have seven or more cards in hand" (CR 508.1c): asked of Kefnet as attackers are
/// declared. Once declared it stays attacking whatever happens to the hand (the ruling).
fn attacks_only_with_seven_cards(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || seven_cards_in_hand(q, attacker)
}

/// "Kefnet can't ... block unless you have seven or more cards in hand" (CR 509.1b).
fn blocks_only_with_seven_cards(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    source != blocker || seven_cards_in_hand(q, blocker)
}

/// "Draw a card, then you may return a land you control to its owner's hand." The drawn card is seen before the land is chosen
/// (CR 608.2c, and the ruling).
fn draw_then_may_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    effects::may_return_one_you_control_to_hand(g, item, |q, id| q.chars(id).is(CardType::Land)).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}"),
        draw_then_may_return_a_land,
        "{3}{U}: Draw a card, then you may return a land you control to its owner's hand.",
    )],
    attack_rules: &[attacks_only_with_seven_cards],
    block_rules: &[blocks_only_with_seven_cards],
    ..oracle::KEFNET_THE_MINDFUL
};
