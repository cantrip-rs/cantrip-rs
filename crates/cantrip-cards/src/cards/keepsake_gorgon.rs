use cantrip_api::*;
use cantrip_mechanics::{effects, lands, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

/// "Target non-Gorgon creature an opponent controls" (CR 115.1, 109.5, 205.3m).
fn non_gorgon_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_not_of_subtype::<{ lands::sub(Subtype::Gorgon) }>(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

const MONSTROSITY: &str = "{5}{B}{B}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, destroy target non-Gorgon creature an opponent controls.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{B}{B}"), monstrosity::monstrosity_of_this::<1>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, effects::destroy_first_target, TRIGGER).targets(&[target(non_gorgon_creature_an_opponent_controls)]),
    ],
    ..oracle::KEEPSAKE_GORGON
};
