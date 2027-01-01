use cantrip_api::*;
use cantrip_mechanics::statics::{have_double_strike, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control with first strike" (CR 702.7, 613.8a): first strike as the layer-6 effects applied so far leave the
/// creature, so one that gains it after Kwende entered is taken in.
fn your_first_strikers(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && so_far.has(Keyword::FirstStrike)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_first_strikers, have_double_strike, "Creatures you control with first strike have double strike.")],
    ..oracle::KWENDE_PRIDE_OF_FEMEREF
};
