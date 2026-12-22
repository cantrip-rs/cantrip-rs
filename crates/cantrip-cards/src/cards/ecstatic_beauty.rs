use cantrip_api::*;
use cantrip_mechanics::{library, suspend};
use cantrip_oracle as oracle;

/// "Exile the top three cards of your library. You may play those cards until end of turn. Put four time counters on each of
/// those cards that has suspend." (CR 701.13a, 122.1, 702.62b): a card with suspend is suspended from then on, whether or not it
/// is played this turn.
fn exile_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = library::exile_top_play_this_turn(g, item.controller, 3);
    g.end_sentence();
    let suspended: Vec<_> = exiled.into_iter().filter(|&card| g.chars(card).keywords.has(Keyword::Suspend)).map(|card| (card, CounterKind::Time, 4)).collect();
    g.add_counters_together(&suspended);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_three),
    abilities: &[suspend::ability(mana("{R}"), "Suspend 4\u{2014}{R}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{R}") }),
    ..oracle::ECSTATIC_BEAUTY
};
