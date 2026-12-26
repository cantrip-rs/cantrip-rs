use cantrip_api::*;
use cantrip_mechanics::{hand, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Reveal the top five cards of your library. Put all creature cards revealed this way into your hand and the rest on the
/// bottom of your library in any order."
fn reveal_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_all_to_hand_rest_to_bottom_in_any_order(g, item, 5, &|card| card.is(CardType::Creature))
}

/// "−3: You may put a green creature card from your hand onto the battlefield." (CR 110.2a), green read through the words of
/// this card's text (CR 612.2).
fn may_put_a_green_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, card| {
        let card = g.chars(card);
        card.is(CardType::Creature) && card.colors.has(green)
    })?;
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Garruk, Caller of Beasts emblem",
    has_cost: false,
    text: "Whenever you cast a creature spell, you may search your library for a creature card, put it onto the battlefield, then shuffle.",
    abilities: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        library::may_search_for_a_creature_onto_the_battlefield,
        "Whenever you cast a creature spell, you may search your library for a creature card, put it onto the battlefield, then shuffle.",
    )],
    ..CardDef::BLANK
};

/// "−7: You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            reveal_five,
            "+1: Reveal the top five cards of your library. Put all creature cards revealed this way into your hand and the rest on the bottom of your library in any order.",
        ),
        ability(loyalty(-3), may_put_a_green_creature, "\u{2212}3: You may put a green creature card from your hand onto the battlefield."),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"Whenever you cast a creature spell, you may search your library for a creature card, put it onto the battlefield, then shuffle.\"",
        ),
    ],
    ..oracle::GARRUK_CALLER_OF_BEASTS
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
