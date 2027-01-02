use cantrip_api::*;
use cantrip_mechanics::modified::is_modified;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each modified creature you control" (CR 601.2f, 602.2b, 700.9): counted as the
/// cost is worked out. A creature is modified by a counter on it, an Equipment attached, or an Aura its controller controls.
fn cost_reduction(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let modified = q
        .permanents_of(asker.controller)
        .into_iter()
        .filter(|&id| q.chars(id).is(CardType::Creature) && is_modified(q, id))
        .count();
    CostDelta::less(modified as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counter_on_target,
            "When this creature enters, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(cost("{4}, {T}"), effects::draw_a_card, "{4}, {T}: Draw a card. This ability costs {1} less to activate for each modified creature you control. (Equipment, Auras you control, and counters are modifications.)")
            .cost_change(cost_reduction),
    ],
    ..oracle::TOWASHI_GUIDE_BOT
};
