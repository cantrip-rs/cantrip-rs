use cantrip_api::*;
use cantrip_mechanics::effects::{plus_one_counter_on_each_creature_you_control, scry_then_draw};
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "Add {G}{G}{G}" as a mode (CR 700.2): the ability is modal and uses the stack, so it is no mana ability (CR 605.1b).
fn add_three_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::G, 3);
    Ok(())
}

/// "Choose one that hasn't been chosen this turn" (CR 700.2): this Galadriel's modes, chosen by anyone, as they went on
/// the stack; a Galadriel that left and came back is a new object (CR 400.7), and with all three chosen the ability is
/// removed (CR 603.3c).
static MODAL: ModalDef = modes(&[
    mode(add_three_green, "Add {G}{G}{G}."),
    mode(plus_one_counter_on_each_creature_you_control, "Put a +1/+1 counter on each creature you control."),
    mode(scry_then_draw::<2>, "Scry 2, then draw a card."),
])
.allowed(history::mode_not_chosen_this_turn);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        &MODAL,
        "Alliance \u{2014} Whenever another creature you control enters, choose one that hasn't been chosen this turn \u{2014} \u{2022} Add {G}{G}{G}. \u{2022} Put a +1/+1 counter on each creature you control. \u{2022} Scry 2, then draw a card.",
    )],
    ..oracle::GALADRIEL_LIGHT_OF_VALINOR
};
