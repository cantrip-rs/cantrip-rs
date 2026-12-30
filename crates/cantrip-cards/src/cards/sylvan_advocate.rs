use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_land_creatures};
use cantrip_oracle as oracle;

/// "As long as you control six or more lands, this creature and land creatures you control get +2/+2." (CR 611.3a, 613.4c):
/// the condition is asked again by each layer pass, as lands come and go. Counted as the layers have them: a land creature is still
/// a land. Vigilance is in the JSON.
fn this_and_your_land_creatures_with_six_lands(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let you = q.controller(source);
    let lands = q.state().battlefield().iter().filter(|&&id| q.controller(id) == you && q.chars(id).is(CardType::Land)).count();
    lands >= 6 && (affected == source || your_land_creatures(q, source, affected, so_far))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        this_and_your_land_creatures_with_six_lands,
        plus_pt::<2, 2>,
        "As long as you control six or more lands, this creature and land creatures you control get +2/+2.",
    )],
    ..oracle::SYLVAN_ADVOCATE
};
