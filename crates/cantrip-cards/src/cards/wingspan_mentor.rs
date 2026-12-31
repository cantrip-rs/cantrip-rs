use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target non-Human creature you control" (CR 115.1, 205.3): a creature you control that is not a Human, read through the layers
/// as the target is chosen (CR 608.2b).
fn non_human_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && targets::creature_not_of_subtype::<{ lands::sub(Subtype::Human) }>(q, asker, t)
}

/// "Put a +1/+1 counter on each creature you control with flying" (CR 122.1, 608.2h): the creatures its controller controls with
/// flying as it resolves, all of them at once (CR 608.2, 101.4). The source is among them if it has flying.
fn plus_one_counter_on_each_creature_you_control_with_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let flyers: Vec<ObjectId> = {
        let q: &dyn Query = &*g;
        q.permanents_of(item.controller).into_iter().filter(|&id| targets::has_flying_creature(q, id)).collect()
    };
    effects::counters_on_each(g, &flyers, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::put_counters_on_target::<{ CounterKind::Flying as usize }, 1>,
            "When this creature enters, put a flying counter on target non-Human creature you control.",
        )
        .targets(&[target(non_human_creature_you_control)]),
        ability(
            cost("{2}{U}").and(TAP),
            plus_one_counter_on_each_creature_you_control_with_flying,
            "{2}{U}, {T}: Put a +1/+1 counter on each creature you control with flying.",
        ),
    ],
    ..oracle::WINGSPAN_MENTOR
};
