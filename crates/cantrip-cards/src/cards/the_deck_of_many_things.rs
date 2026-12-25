use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, triggers};
use cantrip_oracle as oracle;

/// "When that creature dies, its owner loses the game" (CR 603.7, 108.3).
fn its_owner_loses_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        let owner = g.obj(creature).owner;
        g.lose_game(owner);
    }
    Ok(())
}

/// "Roll a d20 and subtract the number of cards in your hand. If the result is 0 or less, discard your hand. 1—9 | Return a card at
/// random from your graveyard to your hand. 10—19 | Draw two cards. 20 | Put a creature card from any graveyard onto the battlefield
/// under your control. When that creature dies, its owner loses the game." (CR 706.2, 706.3): the table reads the result after the
/// subtraction. The creature card is chosen, not targeted (CR 608.2d), and must be if there is one.
fn draw_a_fate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.hand_of(you).len() as i32;
    match g.roll_die_modified(you, 20, -hand).result {
        ..=0 => {
            g.discard_hand(you);
        }
        1..=9 => {
            let cards = g.graveyard_of(you);
            if let Some(card) = library::random_of(g, &cards) {
                g.return_to_hand(&[card]);
            }
        }
        10..=19 => effects::draw(g, item, 2)?,
        20 => {
            let players: Vec<PlayerId> = g.state().apnap().collect();
            let cards: Vec<ObjectId> =
                players.into_iter().flat_map(|player| g.graveyard_of(player)).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
            let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::creature_cards(select::as_many_as_can(1)))?;
            if let Some(&card) = chosen.first() {
                let creature = g.put_onto_battlefield(card, you, false)?;
                if g.is_on_battlefield(creature) {
                    let watch = AbilityRef::delayed(item.ability.card, 0);
                    g.delayed_trigger(DelayedWhen::WhenEvent, item.object, you, watch, Target::Object(creature));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}"),
        draw_a_fate,
        "{2}, {T}: Roll a d20 and subtract the number of cards in your hand. If the result is 0 or less, discard your hand.\n1\u{2014}9 | Return a card at random from your graveyard to your hand.\n10\u{2014}19 | Draw two cards.\n20 | Put a creature card from any graveyard onto the battlefield under your control. When that creature dies, its owner loses the game.",
    )],
    delayed: &[triggered(triggers::THIS_DIES, its_owner_loses_the_game, "When that creature dies, its owner loses the game.")],
    ..oracle::THE_DECK_OF_MANY_THINGS
};
