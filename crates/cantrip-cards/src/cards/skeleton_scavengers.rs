use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

const REGENERATE: &str = "Regenerate this creature. When it regenerates this way, put a +1/+1 counter on it.";

/// "Pay {1} for each +1/+1 counter on this creature" (CR 602.1a): counted as the ability is activated, so counters it gets or loses
/// afterwards change nothing (CR 601.2f, 602.2b).
fn one_for_each_counter(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more(q.obj(asker.source).counters(CounterKind::PlusOne).max(0) as u32)
}

fn when_it_regenerates(g: &mut dyn Game, asker: &Asker, skeleton: ObjectId, _: &[Replaced]) -> Vec<Together> {
    regenerate::when_it_regenerates_this_way(g, asker, &CARD, Target::Object(skeleton))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{0}"),
        regenerate::this_with_more,
        "Pay {1} for each +1/+1 counter on this creature: Regenerate this creature. When it regenerates this way, put a +1/+1 counter on it.",
    )
    .cost_change(one_for_each_counter)],
    granted_replacements: &[regenerate::shield_with_more(when_it_regenerates, REGENERATE)],
    delayed: &[delayed_trigger(effects::plus_one_counter_on_this, "When it regenerates this way, put a +1/+1 counter on it.")],
    ..oracle::SKELETON_SCAVENGERS
};
