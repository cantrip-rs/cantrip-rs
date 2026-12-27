use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "... has vigilance and menace" (CR 702.20, 702.111, 613.1f): both in the one layer-6 effect.
fn have_vigilance_and_menace(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Menace);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            have_vigilance_and_menace,
            "Equipped creature gets +1/+0 for each Gate you control and has vigilance and menace.",
        ),
        static_ability(
            Layer::PtModify,
            attached_object,
            lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Gate) }, false, 1, 0>,
            "Equipped creature gets +1/+0 for each Gate you control and has vigilance and menace.",
        )
        .continues(),
    ],
    ..oracle::GLAIVE_OF_THE_GUILDPACT
};
