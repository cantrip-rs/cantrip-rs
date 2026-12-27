use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Saprolings you control get +2/+2 as long as you have the city's blessing" (CR 702.131c, 613.4c): every permanent the source's
/// controller controls that is a Saproling, only while that player has the designation.
fn your_saprolings_with_the_citys_blessing(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().player(q.controller(source)).citys_blessing
        && statics::your_of_subtype::<{ lands::sub(Subtype::Saproling) }>(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    ascend: true,
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        tokens::create_a_saproling,
        "At the beginning of each upkeep, create a 1/1 green Saproling creature token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        your_saprolings_with_the_citys_blessing,
        statics::plus_pt::<2, 2>,
        "Saprolings you control get +2/+2 as long as you have the city's blessing.",
    )],
    ..oracle::TENDERSHOOT_DRYAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
