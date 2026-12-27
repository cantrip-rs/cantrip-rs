use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, have_flying};
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "Equipped creature has flying and ward {4}." (CR 613.1f): one effect in layer 6. The ward is the creature's own ability
/// (CR 702.21a), so "an opponent" is its controller's.
fn have_flying_and_ward(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_flying(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    delayed: &[ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)")],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying_and_ward, "Equipped creature has flying and ward {4}.")],
    ..oracle::WINGED_BOOTS
};
