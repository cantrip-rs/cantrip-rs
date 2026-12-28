use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, mana, statics, targets};
use cantrip_oracle as oracle;

/// "... has flying and lifelink" (CR 613.1f).
fn have_flying_and_lifelink(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    statics::have_lifelink(q, source, chars);
}

/// Age-Graced Chapel: "This land enters tapped." (CR 614.1d) and "{T}: Add {W} or {B}." (CR 605.1a).
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_one_of(&[Color::White, Color::Black]), "{T}: Add {W} or {B}.")],
    ..oracle::AGE_GRACED_CHAPEL
};

/// Glasswing Grace: "Enchanted creature gets +2/+2 and has flying and lifelink.", one effect in layers 6 and 7c (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying_and_lifelink, "Enchanted creature gets +2/+2 and has flying and lifelink."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and has flying and lifelink.").continues(),
    ],
    back: Some(&BACK),
    ..oracle::GLASSWING_GRACE
};
