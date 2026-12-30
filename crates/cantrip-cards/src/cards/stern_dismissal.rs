use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature or enchantment an opponent controls to its owner's hand." (CR 115.1): the target is a creature or an
/// enchantment on the battlefield that an opponent of the spell's controller controls, judged again as the spell resolves (CR 608.2b).
fn creature_or_enchantment_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_enchantment(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_enchantment_an_opponent_controls)], effects::return_first_target_to_hand),
    ..oracle::STERN_DISMISSAL
};
