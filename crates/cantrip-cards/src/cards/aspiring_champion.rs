use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the
/// battlefield, then shuffle the rest into your library. If that creature is a Demon, it deals damage equal to its power to each
/// opponent." (CR 701.21a, 118.12, 701.20, 120.3): a creature its controller can't sacrifice reveals nothing. With no creature card the
/// whole library is revealed and shuffled. The Demon is what the creature is on the battlefield, and it deals the damage itself.
fn ruinous_ascension(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.can_sacrifice(you, item.object) {
        return Ok(());
    }
    g.sacrifice(you, &[item.object]);
    g.end_sentence();
    let (found, _) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Creature));
    g.end_sentence();
    let entered = match found {
        Some(card) => Some(g.put_onto_battlefield(card, you, false)?),
        None => None,
    };
    g.end_sentence();
    g.shuffle(you);
    g.end_sentence();
    let demon = g.words(item.object).subtype(Subtype::Demon);
    let Some(creature) = entered.filter(|&id| targets::permanent(g, id) && g.chars(id).has_subtype(demon)) else { return Ok(()) };
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    let hits: Vec<(ObjectId, Target, u32)> = g.state().opponents(you).map(|player| (creature, Target::Player(player), power)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        ruinous_ascension,
        "Ruinous Ascension \u{2014} When this creature deals combat damage to a player, sacrifice it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield, then shuffle the rest into your library. If that creature is a Demon, it deals damage equal to its power to each opponent.",
    )],
    ..oracle::ASPIRING_CHAMPION
};
