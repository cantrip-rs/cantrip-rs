use cantrip_api::*;
use cantrip_mechanics::{statics::plus_pt, targets::chars_have_no_abilities};
use cantrip_oracle as oracle;

/// "Creatures with no abilities" (CR 113.3), judged as the +2/+2 is applied in layer 7c (CR 613.4c): one that lost its abilities in
/// layer 6 counts, and one that was given an ability does not (CR 613.1f).
fn creatures_with_no_abilities(q: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && chars_have_no_abilities(q.cards(), so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, creatures_with_no_abilities, plus_pt::<2, 2>, "Creatures with no abilities get +2/+2.")],
    ..oracle::MURAGANDA_PETROGLYPHS
};
