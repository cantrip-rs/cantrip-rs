use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "If it targets a commander" (CR 903.3): any player's, the designation being the card's whatever it looks like now. The enchant
/// ability has already said it is a creature on the battlefield (CR 303.4a).
fn a_commander(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).commander)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // "You may cast this spell as though it had flash if it targets a commander."
    flash_if_targets: Some(a_commander),
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_indestructible, "Enchanted creature has indestructible.")],
    ..oracle::TIMELY_WARD
};
