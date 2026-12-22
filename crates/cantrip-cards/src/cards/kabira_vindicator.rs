use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, other_creatures_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Other creatures you control get +1/+1" while the level symbol "LEVEL 2-4" is in force (CR 711.2a, 613.1g).
fn others_at_two_to_four(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    level_up::in_band::<2, 4>(q.state(), source) && other_creatures_you_control(q, source, affected, so_far)
}

/// "Other creatures you control get +2/+2" while "LEVEL 5+" is in force (CR 711.2a, 613.1g).
fn others_at_five_plus(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    level_up::in_band::<5, { i32::MAX }>(q.state(), source) && other_creatures_you_control(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}{W}"), "Level up {2}{W}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<2, 4>, base_pt::<3, 6>, "LEVEL 2-4: 3/6"),
        static_ability(Layer::PtSet, level_up::this_in_band::<5, { i32::MAX }>, base_pt::<4, 8>, "LEVEL 5+: 4/8"),
        static_ability(Layer::PtModify, others_at_two_to_four, plus_pt::<1, 1>, "LEVEL 2-4: Other creatures you control get +1/+1"),
        static_ability(Layer::PtModify, others_at_five_plus, plus_pt::<2, 2>, "LEVEL 5+: Other creatures you control get +2/+2"),
    ],
    ..oracle::KABIRA_VINDICATOR
};
