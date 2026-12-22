use cantrip_api::*;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

/// "Creatures you control with flying" (CR 613.1f, layer 6 before 7c): `your_creatures` that have flying as the earlier
/// layers made them, so a creature that gains flying in layer 6 is pumped and one that loses it is not.
fn your_fliers(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && so_far.keywords.has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, your_fliers, plus_pt::<1, 1>, "Creatures you control with flying get +1/+1."),
    ],
    ..oracle::FAVORABLE_WINDS
};
