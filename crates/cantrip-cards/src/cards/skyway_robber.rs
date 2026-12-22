use cantrip_api::*;
use cantrip_mechanics::{choose, escape, history, triggers};
use cantrip_oracle as oracle;

/// "Skyway Robber escapes with 'Whenever Skyway Robber deals combat damage to a player, ...'" (CR 702.138d): it has the ability
/// only if it escaped, which nothing that happens to it later changes.
fn escaped_and_deals_combat_damage_to_a_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::deals_combat_damage_to_player(q, source, event).filter(|_| escape::escaped(q, source))
}

/// The "cards exiled with Skyway Robber": those exiled to pay the escape cost of the spell that became it (CR 607.2q), so none
/// from an earlier escape (the ruling) or for an escape another card gave it, and only while they are still in exile.
fn exiled_with_this(q: &dyn Query, robber: ObjectId) -> Vec<ObjectId> {
    let Some(cast) = history::cast_of(q, robber).filter(|cast| cast.granted_by().is_none()) else { return Vec::new() };
    q.history()
        .spell_cost_objects(cast.spell, CostOrigin::CastingWay, CostPart(0))
        .flat_map(|paid| q.found_all_after_move(paid))
        .filter(|&card| q.obj(card).zone.is(ZoneKind::Exile))
        .collect()
}

/// "You may cast an artifact, instant, or sorcery spell from among cards exiled with Skyway Robber without paying its mana cost"
/// (CR 608.2g, 118.9): the spell the card would be is what must be one of the three (CR 601.3e).
fn cast_one_of_them_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = exiled_with_this(g, item.object);
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &exiled,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |g, card, w| {
            let spell = g.chars_as_cast(card, w.way, you);
            [CardType::Artifact, CardType::Instant, CardType::Sorcery].into_iter().any(|kind| spell.is(kind))
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, escaped_and_deals_combat_damage_to_a_player),
        cast_one_of_them_free,
        "Whenever Skyway Robber deals combat damage to a player, you may cast an artifact, instant, or sorcery spell from among cards exiled with Skyway Robber without paying its mana cost.",
    )],
    ways: &[escape::way(mana("{3}{U}"), 5, "Escape\u{2014}{3}{U}, Exile five other cards from your graveyard")],
    ..oracle::SKYWAY_ROBBER
};
