use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

/// Whether you control a blue permanent and whether you control a black one, the color words read through `source`'s text
/// (CR 612.2). One permanent of both colors counts for each.
fn blue_and_black(q: &dyn Query, source: ObjectId, you: PlayerId) -> (bool, bool) {
    let words = q.words(source);
    let permanents = q.permanents_of(you);
    let has = |color: Color| permanents.iter().any(|&id| q.chars(id).colors.has(words.color(color)));
    (has(Color::Blue), has(Color::Black))
}

fn you_control_a_blue_or_black_permanent(q: &dyn Query, me: &Asker) -> bool {
    let (blue, black) = blue_and_black(q, me.source, me.controller);
    blue || black
}

/// "... target creature gets +1/+1 until end of turn. If you control a blue permanent and a black permanent, that creature
/// gets +5/+5 until end of turn instead." (CR 608.2c): which is judged as this resolves.
fn pump_by_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let (blue, black) = blue_and_black(g, item.object, item.controller);
    let n = if blue && black { 5 } else { 1 };
    pump(g, item.object, creature, n, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        pump_by_colors,
        "At the beginning of your upkeep, if you control a blue or black permanent, target creature gets +1/+1 until end of turn. If you control a blue permanent and a black permanent, that creature gets +5/+5 until end of turn instead.",
    )
    .condition(you_control_a_blue_or_black_permanent)
    .targets(&[targets::CREATURE])],
    ..oracle::ANA_SANCTUARY
};
