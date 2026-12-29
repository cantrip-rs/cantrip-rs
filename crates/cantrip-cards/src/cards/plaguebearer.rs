use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{X}{X}{B}: Destroy target nonblack creature with mana value X." (CR 107.3, 601.2b-c, 202.3): X is announced as the ability is
/// activated and the target is chosen after it; the creature must have mana value X and be nonblack, checked again on resolution.
fn nonblack_creature_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONBLACK_CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if targets::mana_value_is_x(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{X}{B}"), effects::destroy_first_target, "{X}{X}{B}: Destroy target nonblack creature with mana value X.")
        .targets(&[target(nonblack_creature_with_mana_value_x)])
        .targets_after_x()],
    ..oracle::PLAGUEBEARER
};
