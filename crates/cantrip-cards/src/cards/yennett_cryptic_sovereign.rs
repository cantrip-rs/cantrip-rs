use cantrip_api::*;
use cantrip_mechanics::{choose, effects, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "You may cast it without paying its mana cost if its mana value is odd" (CR 608.2g, 118.9, 202.3): the revealed card is asked
/// about only when its mana value is odd and it can be cast for nothing (a land or a card with no castable face is not asked).
/// The face is chosen when it has several (`choose::cast_way`), and the cast is made for {0}; a no, or a cast given up (CR 734.1),
/// leaves the card where it was. Commander Spock and Descendants' Path ask by a mana value bound or a type, through
/// `choose::may_cast_free_card` and `effects::may_cast_without_paying`; this is the odd-number test those do not offer.
fn may_cast_odd_mana_value_free(g: &mut dyn Game, player: PlayerId, source: ObjectId, card: ObjectId) -> Result<bool, Suspend> {
    if g.mana_value(card) % 2 == 0 {
        return Ok(false);
    }
    let ways = g.cast_ways_during_resolution_by(card, player);
    if ways.is_empty() || !effects::ask_may(g, player, source, Purpose::CastFree)? {
        return Ok(false);
    }
    let Some(way) = choose::cast_way(g, player, card, ways)? else { return Ok(false) };
    g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way: Some(way.way), caster: Some(player), ..CastTerms::default() })
}

/// "Whenever Yennett attacks, reveal the top card of your library. You may cast it without paying its mana cost if its mana value
/// is odd. If you don't cast it, draw a card." (CR 701.20a, 608.2g, 118.9, 202.3): the top card is revealed and stays revealed
/// while the cast is asked about (every player sees the card the question is about). The draw follows the reveal's end, and is
/// made unless the card was cast; the card drawn is the revealed one, still on top when nothing was cast.
fn reveal_and_may_cast_odd_else_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut cast = false;
    if let Some(&top) = top_of_library(g, you, 1).first() {
        g.begin_effect_reveal(you, &[top]);
        cast = may_cast_odd_mana_value_free(g, you, item.object, top)?;
        g.end_effect_reveal(&[top]);
    }
    if !cast {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        reveal_and_may_cast_odd_else_draw,
        "Whenever Yennett attacks, reveal the top card of your library. You may cast it without paying its mana cost if its mana value is odd. If you don't cast it, draw a card.",
    )],
    ..oracle::YENNETT_CRYPTIC_SOVEREIGN
};
