use cantrip_api::*;
use cantrip_oracle as oracle;

/// "A card you own from outside the game" (CR 400.11): a land is played for nothing, the land drop being the engine's
/// (CR 305.1); any other card is cast for its mana cost, and one with no mana cost can't be (CR 118.6). The engine offers
/// the way to its controller alone, and only for the cards they own outside the game.
fn card_from_outside_the_game(q: &dyn Query, _: &Asker, card: ObjectId, _: PlayerId) -> Option<Cost> {
    let c = q.chars(card);
    if c.is(CardType::Land) {
        return Some(Cost::NONE);
    }
    let def = q.card(c.card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

/// "You may play a card you own from outside the game this turn" (CR 611.2a): a permission for one card, used when it is
/// played and not as Wish resolves, so the card stays outside the game until then and its own timing rules hold.
fn may_play_a_card_from_outside_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_a_way_this_turn(item, item.controller, 0, true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], may_play_a_card_from_outside_the_game),
    lasting_ways: &[GrantedWay {
        text: "You may play a card you own from outside the game this turn.",
        cost: card_from_outside_the_game,
        from: ZoneKind::Sideboard,
        lands: true,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::WISH
};
