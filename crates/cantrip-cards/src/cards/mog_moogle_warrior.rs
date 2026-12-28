use cantrip_api::*;
use cantrip_mechanics::{choose, hand, players, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each player may discard a card. Each player who discarded a card this way draws a card. If a creature card was discarded
/// this way, you create a 1/2 white Moogle creature token with lifelink. Then if a noncreature card was discarded this way,
/// put a +1/+1 counter on each Moogle you control." (CR 101.4, 608.2c, 701.9): in turn order from the active player each
/// player chooses a card of their hand or none, then the chosen cards are discarded together; the discarders each draw, in
/// that order. What was discarded is judged by what it is where it went (CR 701.9c: a card put into a hidden zone unrevealed
/// is neither a creature nor a noncreature card). The Moogle made here gets a counter too if a noncreature card was discarded.
fn dance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let cards = g.state().zone(Zone::hand(player)).to_vec();
        chosen.extend(choose::select(g, player, item.object, Purpose::Discard, cards, select::cards(select::up_to(1)))?);
        Ok(())
    })?;
    let discarded = g.discard_together(&chosen);
    g.end_sentence();
    // The cards discarded are new objects (CR 400.7): each is its owner's, who is therefore a player who did discard.
    let discarders: Vec<PlayerId> = discarded.iter().map(|&card| g.obj(card).owner).collect();
    for &player in order.iter().filter(|player| discarders.contains(player)) {
        g.draw(player, 1);
    }
    g.end_sentence();
    let kinds: Vec<bool> =
        discarded.iter().filter_map(|&card| hand::discarded_chars(&*g, card)).map(|chars| chars.is(CardType::Creature)).collect();
    if kinds.contains(&true) {
        tokens::create(g, item.controller, &tokens::MOOGLE_1_2_LIFELINK, 1)?;
    }
    g.end_sentence();
    if kinds.contains(&false) {
        let moogle = g.words(item.object).subtype(Subtype::Moogle);
        let counters: Vec<(ObjectId, CounterKind, i32)> = g
            .permanents_of(item.controller)
            .into_iter()
            .filter(|&id| g.chars(id).has_subtype(moogle))
            .map(|id| (id, CounterKind::PlusOne, 1))
            .collect();
        g.add_counters_together(&counters);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        dance,
        "Dance \u{2014} At the beginning of your end step, each player may discard a card. Each player who discarded a card this way draws a card. If a creature card was discarded this way, you create a 1/2 white Moogle creature token with lifelink. Then if a noncreature card was discarded this way, put a +1/+1 counter on each Moogle you control.",
    )],
    ..oracle::MOG_MOOGLE_WARRIOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::MOOGLE_1_2_LIFELINK];
