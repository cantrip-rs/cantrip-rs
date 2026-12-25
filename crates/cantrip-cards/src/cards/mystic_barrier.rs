use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

const LEFT: u8 = 0;

/// "Choose left or right" (CR 607.2f): kept by this enchantment for its other ability; a later choice replaces it.
fn choose_left_or_right(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let index = choose::option(g, item.controller, item.object, card, 0..2)?;
    let by = g.linked(item);
    g.remember_chosen(by, ChosenValue::Option(ChosenOption { card, index }));
    Ok(())
}

/// "Each player may attack only the nearest opponent in the last chosen direction and planeswalkers controlled by that opponent"
/// (CR 508.1c): the attacking player's next opponent to the left (the next in turn order, CR 101.4) or to the right, whoever has
/// left the game passed over. No battle is that opponent or a planeswalker. Before a direction is chosen nothing is
/// restricted; creatures put onto the battlefield attacking are not declared (the ruling).
fn attack_only_the_nearest_opponent(q: &dyn Query, asker: &Asker, attacker: ObjectId, attacked: Target) -> bool {
    let Some(direction) = choose::chosen_option(q, asker, &CARD) else { return true };
    let mut others = q.state().turn_order_from(q.controller(attacker)).skip(1);
    let nearest = if direction == LEFT { others.next() } else { others.last() };
    match attacked {
        Target::Player(player) => Some(player) == nearest,
        Target::Object(id) => q.chars(id).is(CardType::Planeswalker) && Some(q.controller(id)) == nearest,
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attack_only_the_nearest_opponent],
    labels: &["left", "right"],
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        choose_left_or_right,
        "When this enchantment enters and at the beginning of your upkeep, choose left or right.",
    )],
    ..oracle::MYSTIC_BARRIER
};
