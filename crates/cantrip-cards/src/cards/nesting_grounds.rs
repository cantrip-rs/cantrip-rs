use cantrip_api::*;
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

/// "A second target permanent" (CR 115.1): any player's permanent, but not the one the first target chose - the two targets
/// must be different permanents (Daghatar the Adamant's ruling for the same wording, 2014-11-24).
fn second_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)) && !q.chosen_targets().contains(&t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}, {T}"),
            counters::move_a_counter_from_first_target_onto_second,
            "{1}, {T}: Move a counter from target permanent you control onto a second target permanent. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::PERMANENT_YOU_CONTROL, target(second_permanent)]),
    ],
    ..oracle::NESTING_GROUNDS
};
