use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "... has flying and lifelink" (CR 613.1f, layer 6).
fn have_flying_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying).with(Keyword::Lifelink);
}

/// "Enchanted creature gets +1/+1 and has flying and lifelink" is one sentence in two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying_and_lifelink, "Enchanted creature gets +1/+1 and has flying and lifelink."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has flying and lifelink.").continues(),
    ],
    ..oracle::GIFT_OF_ORZHOVA
};
