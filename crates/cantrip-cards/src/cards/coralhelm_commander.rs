use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, have_flying, other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{lands, level_up};
use cantrip_oracle as oracle;

/// LEVEL 2-3 (CR 711.2a): the level symbol's abilities apply while the Commander has two or three level counters.
fn level_two_to_three(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && (2..=3).contains(&level_up::levels(view, source))
}

/// LEVEL 4+ (CR 711.2b): the Commander has four or more level counters.
fn level_four(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && level_up::levels(view, source) >= 4
}

/// LEVEL 4+: "Other Merfolk creatures you control get +1/+1." (CR 613.4c): the Merfolk the Commander is not, while
/// it is at level four or higher.
fn other_merfolk_at_level_four(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    level_up::levels(view, source) >= 4 && other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>(view, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{1}"), "Level up {1}")],
    statics: &[
        static_ability(Layer::PtSet, level_two_to_three, base_pt::<3, 3>, "LEVEL 2-3: 3/3"),
        static_ability(Layer::Ability, level_two_to_three, have_flying, "LEVEL 2-3: Flying"),
        static_ability(Layer::PtSet, level_four, base_pt::<4, 4>, "LEVEL 4+: 4/4"),
        static_ability(Layer::Ability, level_four, have_flying, "LEVEL 4+: Flying"),
        static_ability(
            Layer::PtModify,
            other_merfolk_at_level_four,
            plus_pt::<1, 1>,
            "LEVEL 4+: Other Merfolk creatures you control get +1/+1.",
        ),
    ],
    ..oracle::CORALHELM_COMMANDER
};
