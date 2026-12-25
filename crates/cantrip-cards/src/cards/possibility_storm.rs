use cantrip_api::*;
use cantrip_mechanics::{choose, library, triggers};
use cantrip_oracle as oracle;

/// "That player exiles it, then exiles cards from the top of their library until they exile a card that shares a card type with
/// it. That player may cast that card without paying its mana cost. Then they put all cards exiled with this enchantment on the
/// bottom of their library in a random order" (CR 608.2c, 701.13a, 608.2g, 118.9, 607.2a, 205.2a, 401.4).
///
/// The card types are read before the spell leaves the stack, so the library is still searched when the spell is already gone
/// (CR 608.2h, the 2013-04-15 ruling). A spell that has left the stack is not exiled wherever it is now, and only one that did go
/// to exile is among the cards put on the bottom. The card cast for free came from the library, not a hand, so it triggers nothing.
fn exile_it_then_exile_until_shared_type_and_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let player = PlayerId(item.data[0] as u8);
    let linked = g.linked(item);
    let chars = g.chars(spell);
    let types: Vec<CardType> = CardType::ALL.into_iter().filter(|&t| chars.is(t)).collect();
    if g.obj(spell).became.is_none() {
        g.remove_spell(spell, CounterTo::Exile);
        if let Some(exiled) = g.obj(spell).became.filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)) {
            g.link_exiled(&[exiled], linked);
        }
    }
    let shares = |q: &dyn Query, card: ObjectId| {
        let c = q.chars(card);
        types.iter().any(|&t| c.is(t))
    };
    let (_, hit) = library::exile_until(g, player, Some(linked), &shares);
    if let Some(card) = hit {
        let ways = g.cast_ways_during_resolution_by(card, player);
        if !ways.is_empty()
            && matches!(g.ask(player, RequestKind::May { source: item.object, purpose: Purpose::CastFree })?, Answer::Yes)
            && let Some(way) = choose::cast_way(g, player, card, ways)?
        {
            g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way: Some(way.way), caster: Some(player), ..CastTerms::default() })?;
        }
    }
    let group = g.exiled_with(linked);
    library::rest_of_exiled_to_bottom_in_random_order(g, &group);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_from_their_hand),
        exile_it_then_exile_until_shared_type_and_may_cast,
        "Whenever a player casts a spell from their hand, that player exiles it, then exiles cards from the top of their library until they exile a card that shares a card type with it. That player may cast that card without paying its mana cost. Then they put all cards exiled with this enchantment on the bottom of their library in a random order.",
    )],
    ..oracle::POSSIBILITY_STORM
};
