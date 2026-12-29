use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target enchanted permanent to its owner's hand." (CR 115.1, 303.4): a permanent with an Aura attached to it on the
/// battlefield, judged again as the spell resolves (CR 608.2b).
fn enchanted_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::is_enchanted(q, id))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(enchanted_permanent)], effects::return_first_target_to_hand),
    ..oracle::CUT_THE_EARTHLY_BOND
};
