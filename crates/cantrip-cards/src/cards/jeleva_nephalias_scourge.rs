use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "When Jeleva enters, each player exiles the top X cards of their library, where X is the amount of mana spent to cast Jeleva"
/// (CR 406.2, 107.3, 608.2h): each player still in the game, the active player first, exiles the top X cards of their own library
/// together, and those cards are linked to this ability (CR 607.2a). The mana spent is read from the entering permanent as it enters
/// (CR 601.2h); with none spent, nothing is exiled.
fn each_player_exiles_top_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).spent.total() as usize;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut top: Vec<ObjectId> = Vec::new();
    for player in players {
        top.extend(g.state().zone(Zone::library(player)).iter().take(x).copied());
    }
    instruction(g, |g| {
        let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
        g.link_exiled(&exiled, g.linked(item));
    });
    Ok(())
}

/// "Whenever Jeleva attacks, you may cast an instant or sorcery spell from among cards exiled with Jeleva without paying its mana
/// cost" (CR 601.2, 118.9): the instant or sorcery card chosen, up to one, from the cards linked to this ability (CR 607.2a), and cast
/// as the ability resolves or not at all (CR 608.2g), its timing waived and X 0 (CR 107.3b).
fn cast_one_instant_or_sorcery_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let eligible: Vec<ObjectId> = g
        .exiled_with(g.linked(item))
        .into_iter()
        .filter(|&card| g.chars(card).is(CardType::Instant) || g.chars(card).is(CardType::Sorcery))
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::CastFree, eligible, select::cards(select::up_to(1)))?;
    if let Some(&card) = chosen.first() {
        effects::may_cast_without_paying(g, you, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            each_player_exiles_top_x,
            "When Jeleva enters, each player exiles the top X cards of their library, where X is the amount of mana spent to cast Jeleva.",
        ),
        triggered(
            THIS_ATTACKS,
            cast_one_instant_or_sorcery_free,
            "Whenever Jeleva attacks, you may cast an instant or sorcery spell from among cards exiled with Jeleva without paying its mana cost.",
        ),
    ],
    ..oracle::JELEVA_NEPHALIAS_SCOURGE
};
