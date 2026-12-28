use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target enchanted permanent" (CR 115.1, 303.4b): a permanent with an Aura attached to it, whoever controls the Aura.
fn enchanted_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && targets::is_enchanted(q, id))
}

/// "Destroy target enchanted permanent." (CR 701.8a, 303.4b, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(enchanted_permanent)], effects::destroy_first_target),
    ..oracle::VENOMOUS_VINES
};
