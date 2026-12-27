use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, targets, triggers};
use cantrip_oracle as oracle;

fn assassin_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Assassin)))
}

fn remember_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if let Some(card) = targets::object(g, item, 0) {
        let exiled = g.exile(card);
        g.add_counters_by(you, exiled, CounterKind::Memory, 1);
        g.end_sentence();
    }
    let remembered = |id: &ObjectId| {
        let card = g.obj(*id);
        card.is_card() && card.counters(CounterKind::Memory) > 0 && g.chars(*id).is(CardType::Creature)
    };
    let cards: Vec<ObjectId> = g.state().zone(Zone::exile(you)).iter().copied().filter(remembered).collect();
    let copies: Vec<Copiable> = cards.iter().map(|&card| g.copiable_values(card)).collect();
    let tokens = combat::create_copies_tapped_and_attacking(g, item, &copies)?;
    delayed::at_end_of_combat_about(g, item, 0, &tokens);
    Ok(())
}

/// First strike (CR 702.7), and an attack trigger that does two things in order (CR 608.2c): the target, if there is one, is exiled with a
/// memory counter, and then every creature card its controller owns in exile with a memory counter on it - whatever put the counter
/// there - is copied (CR 707.2). The tokens are exiled at end of combat by one delayed trigger (CR 603.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        remember_and_copy,
        "Whenever Alta\u{ef}r attacks, exile up to one target Assassin creature card from your graveyard with a memory counter on it. Then for each creature card you own in exile with a memory counter on it, create a tapped and attacking token that's a copy of it. Exile those tokens at end of combat.",
    )
    .targets(&[target(assassin_creature_card_in_your_graveyard).optional()])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile those tokens at end of combat.")],
    ..oracle::ALTA_R_IBN_LAAHAD
};
