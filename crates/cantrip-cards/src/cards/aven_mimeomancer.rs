use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "PutCounters",
    "put a feather counter on the target creature?",
    "It has base power and toughness 3/1 and flying for as long as it has one",
    "Put a counter",
    "Don't",
);

/// "You may put a feather counter on target creature. If you do, that creature has base power and toughness 3/1 and has flying for as
/// long as it has a feather counter on it." (CR 122.1, 611.2b, 613.4b): only if the counter was put; the effect lasts while the creature
/// has one, whatever becomes of this creature.
fn feather(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let before = g.obj(creature).counters(CounterKind::Feather);
    g.add_counters(creature, CounterKind::Feather, 1);
    if g.obj(creature).counters(CounterKind::Feather) > before {
        g.end_sentence();
        instruction(g, |g| {
            for kind in [EffectKind::SetPt(3, 1), EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying]))] {
                g.add_effect(item.object, creature, kind, Duration::WhileCounter(CounterKind::Feather));
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        feather,
        "At the beginning of your upkeep, you may put a feather counter on target creature. If you do, that creature has base power and toughness 3/1 and has flying for as long as it has a feather counter on it.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::AVEN_MIMEOMANCER
};
