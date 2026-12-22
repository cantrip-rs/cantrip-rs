use cantrip_api::*;
use cantrip_mechanics::{
    attach::attached_object,
    cost_reduction, effects,
    statics::{have_haste, plus_pt},
    targets,
    triggers::THIS_ENTERS,
};
use cantrip_oracle as oracle;

/// "Untap each creature you control" (CR 701.26b) and "If it's your main phase, there is an additional combat phase after this
/// phase" (CR 500.8, 505.1): the untap always happens, the extra combat phase follows the main phase it is in only while that main
/// phase is the controller's own (CR 505.1), judged as the trigger resolves.
fn untap_creatures_and_extra_combat_in_your_main_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_all_creatures_you_control(g, item)?;
    let your_main_phase = g.state().turn.active == item.controller && g.state().turn.step().is_main();
    if your_main_phase {
        g.add_combat_phase();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        THIS_ENTERS,
        untap_creatures_and_extra_combat_in_your_main_phase,
        "When this Aura enters, untap each creature you control. If it's your main phase, there is an additional combat phase after this phase.",
    )],
    statics: &[
        // "Enchanted creature gets +2/+2 and has haste" (CR 613.4c, 702.10): the haste in layer 6, the size in layer 7c.
        static_ability(Layer::Ability, attached_object, have_haste, "Enchanted creature gets +2/+2 and has haste."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and has haste.").continues(),
    ],
    own_cost_changes: &[cost_reduction::less_if_a_creature_died_this_turn::<3>],
    ..oracle::GRIM_REAPERS_SPRINT
};
