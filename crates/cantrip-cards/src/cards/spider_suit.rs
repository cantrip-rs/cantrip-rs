use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::{also_a, plus_pt};
use cantrip_oracle as oracle;

/// "... is a Spider Hero in addition to its other types" (CR 205.1b, 613.1d, layer 4): both creature types at once.
fn also_a_spider_hero(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    also_a::<{ sub(Subtype::Spider) }>(view, source, chars);
    also_a::<{ sub(Subtype::Hero) }>(view, source, chars);
}

/// "Equipped creature gets +2/+2 and is a Spider Hero in addition to its other types" (CR 301.5, 205.1b): the two creature types are
/// added together in the type-changing layer (CR 613.1d) and the bonus in the power/toughness layer (CR 613.4c); "Equip {3}" is the
/// keyword (CR 702.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[
        static_ability(Layer::Type, attached_object, also_a_spider_hero, "Equipped creature is a Spider Hero in addition to its other types."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SPIDER_SUIT
};
