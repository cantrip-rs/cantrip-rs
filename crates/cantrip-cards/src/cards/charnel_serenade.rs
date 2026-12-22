use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, suspend};
use cantrip_oracle as oracle;

/// "Return a creature card from your graveyard to the battlefield with a finality counter on it" (CR 122.6, 614.1c): the
/// controller chooses one creature card in their own graveyard, after the surveil; nothing when there is none.
fn return_a_creature_card_with_finality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = g.state().zone(Zone::graveyard(you)).iter().copied().collect();
    let rule = select::creature_cards(select::as_many_as_can(1));
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, rule)?.first() {
        g.put_onto_battlefield_with_counters(card, you, false, &[(CounterKind::Finality, 1)])?;
    }
    Ok(())
}

/// "Surveil 3, then return a creature card from your graveyard to the battlefield with a finality counter on it. Exile Charnel
/// Serenade with three time counters on it." Its only cast from hand is at {4}{B}{B}; the suspend at {2}{B} is the other.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 3)?;
    return_a_creature_card_with_finality(g, item)?;
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[suspend::ability(mana("{2}{B}"), "Suspend 3\u{2014}{2}{B}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{B}") }),
    ..oracle::CHARNEL_SERENADE
};
