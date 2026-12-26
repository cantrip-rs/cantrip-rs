use cantrip_api::*;
use cantrip_mechanics::{effects, scry, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of cards looked at while
/// scrying this way." (CR 611.2a, 601.2f): X is the event's own number, fixed as the ability triggers. Each scry makes an effect of
/// its own, and one spell uses up all of them.
fn next_instant_or_sorcery_costs_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn_by(item, item.controller, 0, item.data[0]);
    Ok(())
}

fn costs_less_by_the_cards_looked_at(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(_) => CostDelta::less(q.replacement_value()),
        _ => CostDelta::NONE,
    }
}

fn instant_or_sorcery(q: &dyn Query, spell: ObjectId) -> bool {
    let spell = q.chars(spell);
    spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
}

/// "+2: Draw a card, then scry 2."
fn draw_then_scry_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    scry(g, item.controller, item.object, 2)
}

/// "−3: Exile the top card of your library. Create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to that
/// card's mana value." (CR 406.2, 202.3): X is 0 in its cost (CR 107.3g); an empty library exiles nothing and makes no token.
fn exile_top_for_faerie_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = top_of_library(g, item.controller, 1).first() else { return Ok(()) };
    let count = g.mana_value(top);
    g.exile(top);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::FAERIE_DRAGON, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SCRIED, triggers::you_scry_looking_at),
            next_instant_or_sorcery_costs_less,
            "Whenever you scry, the next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of cards looked at while scrying this way.",
        ),
        ability(loyalty(2), draw_then_scry_two, "+2: Draw a card, then scry 2."),
        ability(
            loyalty(-3),
            exile_top_for_faerie_dragons,
            "\u{2212}3: Exile the top card of your library. Create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to that card's mana value.",
        ),
    ],
    lasting_cost_changes: &[LastingCostChange {
        text: "The next instant or sorcery spell you cast this turn costs less to cast, by the number of cards you looked at while scrying.",
        change: costs_less_by_the_cards_looked_at,
        next: Some(instant_or_sorcery),
    }],
    ..oracle::ELMINSTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_DRAGON];
