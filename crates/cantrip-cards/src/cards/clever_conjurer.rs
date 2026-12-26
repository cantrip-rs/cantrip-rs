use cantrip_api::*;
use cantrip_mechanics::library::object_names;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target permanent not named Clever Conjurer" (CR 115.1, 201.2a): a permanent on the battlefield none of whose names is that one.
fn permanent_not_named_clever_conjurer(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if !object_names(q, id).contains(&"Clever Conjurer"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::untap_targets,
        "Mage Hand \u{2014} {T}: Untap target permanent not named Clever Conjurer. Activate only as a sorcery.",
    )
    .targets(&[target(permanent_not_named_clever_conjurer)])
    .sorcery_speed()],
    ..oracle::CLEVER_CONJURER
};
