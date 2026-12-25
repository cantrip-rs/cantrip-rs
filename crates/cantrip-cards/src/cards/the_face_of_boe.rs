use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// The suspend cost of a card in your hand, which the Face may cast for it (CR 702.62a): the cost the card's definition
/// prints, and none for a card without suspend.
fn suspend_cost(g: &dyn Game, card: ObjectId) -> Option<ManaCost> {
    g.card(g.obj(card).card).suspend.map(|s| s.cost)
}

/// "You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost." (CR 118.9,
/// 608.2g): as the ability resolves, the controller may choose a card in their hand with suspend that could be cast now for
/// that cost, and it is cast for it, judged for the way and the targets any cast has. The cost is the card's suspend cost, not
/// the mana cost, so the spell is not exiled with time counters; a card with no suspend cost is never offered.
fn cast_a_suspend_spell_for_its_suspend_cost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let mut eligible: Vec<ObjectId> = Vec::new();
    for &card in &hand {
        let Some(cost) = suspend_cost(&*g, card) else { continue };
        if !g.cast_ways_during_resolution_as(card, CastTerms { instead: Some(cost), caster: Some(you), ..CastTerms::default() }).is_empty() {
            eligible.push(card);
        }
    }
    let Some(&card) = choose::cards_from(g, you, item.object, Purpose::Cast, hand, eligible, 1, true)?.first() else {
        return Ok(());
    };
    let Some(cost) = suspend_cost(&*g, card) else { return Ok(()) };
    let terms = CastTerms { instead: Some(cost), caster: Some(you), ..CastTerms::default() };
    let ways = g.cast_ways_during_resolution_as(card, terms);
    let Some(way) = choose::cast_way(g, you, card, ways)? else { return Ok(()) };
    g.cast_during_resolution_as(card, CastTerms { way: Some(way.way), ..terms })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, cast_a_suspend_spell_for_its_suspend_cost, "{T}: You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost. Activate only as a sorcery.")
        .sorcery_speed()],
    ..oracle::THE_FACE_OF_BOE
};
