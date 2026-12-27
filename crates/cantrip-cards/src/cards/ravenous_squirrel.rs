use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice an artifact or creature" (CR 701.21a, 603.10a): an artifact or creature of yours that a sacrifice moved
/// from the battlefield, read as it was when it left, so a land sacrificed while it was a creature counts. One trigger for each
/// permanent (CR 603.2c): an artifact creature is one permanent.
fn you_sacrifice_an_artifact_or_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = triggers::sacrificed_by(q, me.controller, event)?;
    if filters::artifact_or_creature(q, me, sacrificed) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_an_artifact_or_creature),
            effects::plus_one_counter_on_this,
            "Whenever you sacrifice an artifact or creature, put a +1/+1 counter on this creature.",
        ),
        ability(
            cost("{1}{B}{G}").and(sacrifice(1, filters::artifact_or_creature)),
            effects::gain_life_then_draw::<1, 1>,
            "{1}{B}{G}, Sacrifice an artifact or creature: You gain 1 life and draw a card.",
        ),
    ],
    ..oracle::RAVENOUS_SQUIRREL
};
