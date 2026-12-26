use cantrip_api::*;
use cantrip_mechanics::{choose, creature_cards_in_graveyard, exile_this_then_return_it_transformed, players, pump, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice unless they discard a card" (CR 118.12a, 701.21a, 101.4): each opponent in turn
/// order chooses, and then every sacrifice and discard happens at once. One with a creature to sacrifice does one of the two, a card
/// in hand permitting; one with none has nothing to sacrifice, and may still discard a card or not.
fn each_opponent_sacrifices_or_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    let mut chosen: Vec<Together> = Vec::new();
    for opponent in opponents {
        if g.permanents_of(opponent).into_iter().any(|id| g.chars(id).is(CardType::Creature) && g.can_sacrifice(opponent, id)) {
            players::must_sacrifice_or_discard(g, item, opponent, targets::filters::creature, &mut chosen)?;
        } else {
            let hand = g.state().zone(Zone::hand(opponent)).to_vec();
            let discarded = choose::select(g, opponent, item.object, Purpose::Discard, hand, select::cards(select::up_to(1)))?;
            chosen.extend(discarded.into_iter().map(|card| Together::Discard { card }));
        }
    }
    g.together(&chosen);
    Ok(())
}

/// "It gets +X/+0 until end of turn, where X is the number of creature cards in defending player's graveyard" (CR 508.5, 608.2h):
/// counted as the ability resolves, the defending player being the one this creature attacks, or the controller of the
/// planeswalker or battle's protector it attacks.
fn grow_by_the_dead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let x = creature_cards_in_graveyard(g, defender) as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

const TEXT: &str = "I, II \u{2014} Each opponent sacrifices a creature of their choice unless they discard a card.";

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow_by_the_dead,
        "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creature cards in defending player's graveyard.",
    )],
    ..oracle::ANIMUS_OF_NIGHTS_REACH
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, each_opponent_sacrifices_or_discards, TEXT),
        chapter(2, each_opponent_sacrifices_or_discards, TEXT),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    labels: &["Sacrifice a creature", "Discard a card"],
    back: Some(&BACK),
    ..oracle::THE_LONG_REACH_OF_NIGHT
};
