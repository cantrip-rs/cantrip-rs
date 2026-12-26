use cantrip_api::*;
use cantrip_mechanics::{copy, cost_reduction, effects, history, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Rowan deals 1 damage to each opponent. If you've drawn three or more cards this turn, she deals 3 damage to each opponent
/// instead." (CR 120.3, 614.1a)
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if history::drawn_this_turn(g, item.controller) >= 3 { 3 } else { 1 };
    effects::damage_each_opponent(g, item, n);
    Ok(())
}

const COPY_IT: Question = Question::new("CopySpell", "pay {cost} to copy that spell?", "You may choose new targets for the copy", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, copy that spell. You may choose new targets for the copy." (CR 118.12, 707.10): once for each time it
/// triggers (the ruling).
fn pay_to_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &COPY_IT)? {
        copy::copy_the_cast_spell(g, item)?;
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Rowan, Scholar of Sparks emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        pay_to_copy,
        "Whenever you cast an instant or sorcery spell, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.",
    )],
    text: "Whenever you cast an instant or sorcery spell, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.",
    ..CardDef::BLANK
};

fn minus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

// --- Will, Scholar of Frost ----------------------------------------------------------------------------------------

/// "+1: Up to one target creature has base power and toughness 0/2 until your next turn." (CR 613.4b): counters and other changes still
/// apply on top (the ruling).
fn base_zero_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::SetPt(0, 2), Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    Ok(())
}

/// "−7: Exile up to five target permanents. For each permanent exiled this way, its controller creates a 4/4 blue and red Elemental
/// creature token." (CR 406.2, 608.2h): for each that did reach exile, a token too, whoever last controlled it; the Elementals are
/// created together.
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    let exiled = g.exile_all(&permanents);
    g.end_sentence();
    let elemental = g.card_id(&tokens::ELEMENTAL_4_4_BLUE_RED);
    let elementals: Vec<(CardId, PlayerId)> = permanents
        .into_iter()
        .filter(|&permanent| g.obj(permanent).became.is_some_and(|card| exiled.contains(&card)))
        .map(|permanent| (elemental, g.controller(permanent)))
        .collect();
    g.create_tokens_together(&elementals)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[
        ability(loyalty(1), base_zero_two, "+1: Up to one target creature has base power and toughness 0/2 until your next turn.").targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-3), draw_two, "\u{2212}3: Draw two cards."),
        ability(
            loyalty(-7),
            minus_seven,
            "\u{2212}7: Exile up to five target permanents. For each permanent exiled this way, its controller creates a 4/4 blue and red Elemental creature token.",
        )
        .targets(&[targets::PERMANENT.between(0, 5)]),
    ],
    ..oracle::WILL_SCHOLAR_OF_FROST
};

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Rowan deals 1 damage to each opponent. If you've drawn three or more cards this turn, she deals 3 damage to each opponent instead."),
        ability(
            loyalty(-4),
            minus_four,
            "\u{2212}4: You get an emblem with \"Whenever you cast an instant or sorcery spell, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.\"",
        ),
    ],
    back: Some(&BACK),
    ..oracle::ROWAN_SCHOLAR_OF_SPARKS
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM, &tokens::ELEMENTAL_4_4_BLUE_RED];
