use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, replacements, targets, tokens};
use cantrip_oracle as oracle;

fn deathtouch_and_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>(g, item)?;
    g.end_sentence();
    let Some(token) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(token, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Exile all cards from all graveyards, then create a 1/1 white Spirit creature token with flying for each card exiled this way" (CR
/// 608.2c): only the cards that arrived in exile are counted.
fn exile_all_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = graveyards::cards_in_graveyards(g.state()).collect();
    let exiled = g.exile_all(&cards).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).count() as u32;
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, exiled)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            deathtouch_and_a_counter,
            "+1: Creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on up to one target creature token you control.",
        )
        .targets(&[targets::CREATURE_TOKEN_YOU_CONTROL.optional()]),
        ability(
            loyalty(-2),
            replacements::make_replacement_this_turn,
            "\u{2212}2: Until end of turn, if one or more tokens would be created under your control, twice that many of those tokens are created instead.",
        ),
        ability(
            loyalty(-6),
            exile_all_graveyards,
            "\u{2212}6: Exile all cards from all graveyards, then create a 1/1 white Spirit creature token with flying for each card exiled this way.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::TokenCreation,
        |q, asker, _, proposal| replacements::tokens_under_your_control(q, asker, proposal),
        |q, asker, _, proposal| replacements::twice_that_many_tokens(q, asker, proposal),
        "twice that many of those tokens are created instead",
    )
    .text("Until end of turn, if one or more tokens would be created under your control, twice that many of those tokens are created instead.")],
    ..oracle::KAYA_GEIST_HUNTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
