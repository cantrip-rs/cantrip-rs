use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equipped_creature_cant_be_blocked};
use cantrip_oracle as oracle;

/// "Equipped creature ... has shroud." (CR 702.18a, layer 6): an ability the creature gains, so an effect that removes
/// abilities later in timestamp order takes it away, while "can't be blocked" - a rule of the Equipment's - stays.
fn has_shroud(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Shroud);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(Layer::Ability, attached_object, has_shroud, "Equipped creature can't be blocked and has shroud.")],
    block_rules: &[equipped_creature_cant_be_blocked],
    ..oracle::WHISPERSILK_CLOAK
};
