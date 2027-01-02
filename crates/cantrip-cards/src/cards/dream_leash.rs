use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "You can't choose an untapped permanent as this spell's target as you cast it." (CR 601.2c).
fn is_tapped(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).tapped)
}

/// "Enchant permanent" (CR 303.4a), its target a tapped one as the spell is cast and only then (`TargetSpec::as_cast`), and
/// "You control enchanted permanent." (CR 613.1b, layer 2), for as long as the Aura is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT.chosen_as_cast(is_tapped)),
    statics: &[control_changing(attached_object, "You control enchanted permanent.")],
    ..oracle::DREAM_LEASH
};
