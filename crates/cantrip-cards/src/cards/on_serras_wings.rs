use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature is legendary" (CR 205.4a, 613.1d, layer 4): the supertype is added to what the creature is.
fn is_legendary(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.legendary = true;
}

/// "... has flying, vigilance, and lifelink" (CR 613.1f, layer 6).
fn have_flying_vigilance_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying).with(Keyword::Vigilance).with(Keyword::Lifelink);
}

/// The one sentence is in three layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Type, attached_object, is_legendary, "Enchanted creature is legendary, gets +1/+1, and has flying, vigilance, and lifelink."),
        static_ability(Layer::Ability, attached_object, have_flying_vigilance_and_lifelink, "Enchanted creature is legendary, gets +1/+1, and has flying, vigilance, and lifelink.").continues(),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature is legendary, gets +1/+1, and has flying, vigilance, and lifelink.").continues(),
    ],
    ..oracle::ON_SERRAS_WINGS
};
