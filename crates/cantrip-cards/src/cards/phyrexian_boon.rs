use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature ... as long as it's black" (CR 613.4c, layer 7c): the attached creature, while its colors as the earlier
/// layers made them (CR 613.1e, layer 5) include black, read through this card's words (CR 612).
fn enchanted_creature_is_black(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.colors.has(q.words(source).color(Color::Black))
}

/// "Otherwise, it gets -1/-2": the attached creature when it is not black.
fn enchanted_creature_is_not_black(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && !so_far.colors.has(q.words(source).color(Color::Black))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, enchanted_creature_is_black, plus_pt::<2, 1>, "Enchanted creature gets +2/+1 as long as it's black."),
        static_ability(Layer::PtModify, enchanted_creature_is_not_black, plus_pt::<-1, -2>, "Otherwise, it gets -1/-2."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::PHYREXIAN_BOON
};
