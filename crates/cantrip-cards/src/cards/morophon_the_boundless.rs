use cantrip_api::*;
use cantrip_mechanics::chosen_type::{enters_choosing_a_creature_type, other_creatures_you_control_of_chosen_type};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "Spells of the chosen type you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only the amount of colored mana
/// you pay." (CR 601.2f, 118.7): only its controller's spells, of any card type - a creature spell or a Kindred one, which
/// shares the creature types (CR 205.3m) - that have the chosen type as they are cast (a changeling spell has every one,
/// CR 702.73a). Up to one
/// mana of each color comes off, and never generic mana (`CostDelta::less_colored_only`; the 2019-06-14 rulings: {4}{R}{W}{W}
/// costs {4}{W}, and {2}{W/U}{W/U} announced as {2}{W}{U} costs {2}).
fn spells_of_the_chosen_type_cost_wubrg_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) {
        return CostDelta::NONE;
    }
    match q.state().chosen_subtype(q.text_linked(source)) {
        Some(chosen) if q.chars(spell).has_subtype(chosen) => CostDelta::less_colored_only(mana("{W}{U}{B}{R}{G}")),
        _ => CostDelta::NONE,
    }
}

/// Changeling (CR 702.73a) is a core keyword. "As Morophon enters, choose a creature type." (CR 614.12a, 205.3m), kept on the
/// permanent (CR 607.2d). "Other creatures you control of the chosen type get +1/+1." (CR 613.4c): Morophon, every creature
/// type itself, is left out.
pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    cost_changes: &[spells_of_the_chosen_type_cost_wubrg_less],
    statics: &[static_ability(Layer::PtModify, other_creatures_you_control_of_chosen_type, plus_pt::<1, 1>, "Other creatures you control of the chosen type get +1/+1.")],
    ..oracle::MOROPHON_THE_BOUNDLESS
};
