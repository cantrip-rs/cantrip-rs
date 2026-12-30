use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Target attacking creature an opponent controls" (CR 115.1, 508.1): an attacking creature whose controller is not the
/// activating player. The filter is local because main has no attacking-creature-an-opponent-controls target.
fn attacking_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "Exile target attacking creature an opponent controls. At the beginning of the next end step, return it to the battlefield
        // tapped under its owner's control." (CR 603.7, 110.2a): the target still legal is exiled and its delayed return set up.
        ability(cost("{4}").and(TAP), delayed::exile_targets_then_return_at_next_end_step_0, "{4}, {T}: Exile target attacking creature an opponent controls. At the beginning of the next end step, return it to the battlefield tapped under its owner's control.")
            .targets(&[target(attacking_creature_an_opponent_controls)]),
    ],
    delayed: &[delayed_trigger(delayed::return_exiled_tapped_to_battlefield, "At the beginning of the next end step, return it to the battlefield tapped under its owner's control.")],
    ..oracle::MYSTIFYING_MAZE
};
