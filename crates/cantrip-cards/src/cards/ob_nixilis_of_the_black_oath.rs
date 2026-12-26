use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "+2: Each opponent loses 1 life. You gain life equal to the life lost this way." (CR 119.3)
fn plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 1);
    Ok(())
}

/// "−2: Create a 5/5 black Demon creature token with flying. You lose 2 life."
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_demon(g, item)?;
    g.end_sentence();
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "You gain X life and draw X cards, where X is the sacrificed creature's power" (CR 608.2h): the power the creature the cost
/// sacrificed last had on the battlefield; a negative one is 0 (CR 107.1b).
fn gain_and_draw_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.cost_objects(item).first().and_then(|&creature| g.chars(creature).power).unwrap_or(0).max(0);
    g.gain_life(item.controller, x);
    g.draw(item.controller, x as u32);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Ob Nixilis of the Black Oath emblem",
    has_cost: false,
    abilities: &[ability(
        cost("{1}{B}").and(sacrifice(1, targets::filters::creature)),
        gain_and_draw_its_power,
        "{1}{B}, Sacrifice a creature: You gain X life and draw X cards, where X is the sacrificed creature's power.",
    )
    .from(ZoneKind::Command)],
    text: "{1}{B}, Sacrifice a creature: You gain X life and draw X cards, where X is the sacrificed creature's power.",
    ..CardDef::BLANK
};

fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), plus_two, "+2: Each opponent loses 1 life. You gain life equal to the life lost this way."),
        ability(loyalty(-2), minus_two, "\u{2212}2: Create a 5/5 black Demon creature token with flying. You lose 2 life."),
        ability(
            loyalty(-8),
            minus_eight,
            "\u{2212}8: You get an emblem with \"{1}{B}, Sacrifice a creature: You gain X life and draw X cards, where X is the sacrificed creature's power.\"",
        ),
    ],
    ..oracle::OB_NIXILIS_OF_THE_BLACK_OATH
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON, &EMBLEM];
