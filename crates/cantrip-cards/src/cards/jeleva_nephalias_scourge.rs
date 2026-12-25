use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::{THIS_ATTACKS, THIS_ENTERS}};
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
/// cost" (CR 601.2, 118.9): up to one of the cards linked to this ability (CR 607.2a), cast as it resolves or not at all (CR
/// 608.2g), its timing waived and X 0 (CR 107.3b). The spell is what must be an instant or sorcery (CR 601.3e), so a creature
/// card's Adventure may be (CR 716.3a).
fn cast_one_instant_or_sorcery_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = g.exiled_with(g.linked(item));
    let free = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &exiled, 1, free, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
    })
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
