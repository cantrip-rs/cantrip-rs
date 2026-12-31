use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Activate only if you've cast an instant or sorcery spell this turn" (CR 602.5b): asked of the history as the ability is
/// activated: a spell cast earlier this turn by its controller that was an instant or a sorcery as it was cast, whatever has
/// become of it since (resolved, countered or still on the stack). A copy is not cast (CR 707.10) and is not in the history.
fn cast_an_instant_or_sorcery_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::instants_and_sorceries_cast_this_turn(q, asker.controller) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}").and(TAP), add_any_color(1), "{1}, {T}: Add one mana of any color."),
        ability(TAP, effects::plus_one_counters_on_target::<1>, "{T}: Put a +1/+1 counter on target creature. Activate only as a sorcery and only if you've cast an instant or sorcery spell this turn.")
            .targets(&[targets::CREATURE])
            .sorcery_speed()
            .condition(cast_an_instant_or_sorcery_this_turn),
    ],
    ..oracle::HALL_OF_ORACLES
};
