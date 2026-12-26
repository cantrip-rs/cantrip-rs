use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "Choose left or right. Starting with you and proceeding in the chosen direction, each player chooses a creature controlled by the
/// next player in that direction. Each player gains control of the creature they chose." (CR 608.2d, 611.2a, 613.1b): the next player
/// in turn order sits to the left (CR 101.4). Nothing is targeted, a player whose neighbor controls no creature chooses none, and the
/// creatures all change hands at once (CR 603.2c), after every choice.
fn succession(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let card = g.card_id(&CARD);
    let right = choose::option(g, you, item.object, card, 0..2)? == 1;
    g.end_sentence();
    let mut seats: Vec<PlayerId> = g.state().turn_order_from(you).collect();
    if right {
        seats[1..].reverse();
    }
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    players::each_in_turn(g, &seats, |g, player| {
        let at = seats.iter().position(|&seat| seat == player).unwrap_or(0);
        let next = seats[(at + 1) % seats.len()];
        let theirs = if next == player { Vec::new() } else { g.permanents_of(next) };
        let creatures = theirs.into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let picked = choose::select(g, player, item.object, Purpose::Choose, creatures, select::creature_cards(select::as_many_as_can(1)))?;
        chosen.extend(picked.into_iter().map(|creature| (creature, player)));
        Ok(())
    })?;
    instruction(g, |g| {
        g.settle_once(&mut |g| {
            for &(creature, player) in &chosen {
                g.gain_control(item.object, creature, player, Duration::Indefinite);
            }
        });
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Left", "Right"],
    spell: spell(&[], succession),
    ..oracle::ORDER_OF_SUCCESSION
};
