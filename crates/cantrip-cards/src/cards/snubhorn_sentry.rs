use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "This creature gets +3/+0 as long as you have the city's blessing" (CR 702.131c, 613.4c).
fn itself_with_the_citys_blessing(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().player(q.controller(source)).citys_blessing && statics::itself(q, source, affected, so_far)
}

/// "Ascend" (CR 702.131b).
pub static CARD: CardDef = CardDef {
    ascend: true,
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_the_citys_blessing,
        statics::plus_pt::<3, 0>,
        "This creature gets +3/+0 as long as you have the city's blessing.",
    )],
    ..oracle::SNUBHORN_SENTRY
};
