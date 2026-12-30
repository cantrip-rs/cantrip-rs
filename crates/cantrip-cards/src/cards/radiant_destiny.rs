use cantrip_api::*;
use cantrip_mechanics::{chosen_type, statics};
use cantrip_oracle as oracle;

/// "As long as you have the city's blessing, they also have vigilance" (CR 702.131c, 613.1f): the creatures of the chosen
/// type under the controller's control, only while that player has the designation.
fn chosen_creatures_with_the_citys_blessing(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().player(q.controller(source)).citys_blessing && chosen_type::creatures_you_control_of_chosen_type(q, source, affected, so_far)
}

/// "Ascend" (CR 702.131b): the engine gives the city's blessing the moment its controller controls ten or more permanents.
pub static CARD: CardDef = CardDef {
    ascend: true,
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    statics: &[
        static_ability(Layer::PtModify, chosen_type::creatures_you_control_of_chosen_type, statics::plus_pt::<1, 1>, "Creatures you control of the chosen type get +1/+1."),
        static_ability(
            Layer::Ability,
            chosen_creatures_with_the_citys_blessing,
            statics::have_vigilance,
            "As long as you have the city's blessing, they also have vigilance.",
        ),
    ],
    ..oracle::RADIANT_DESTINY
};
