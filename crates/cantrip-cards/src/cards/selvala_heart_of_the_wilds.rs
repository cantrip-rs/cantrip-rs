use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, mana, targets, triggers::ANOTHER_CREATURE_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Draw", "draw a card?", "Its power is greater than each other creature's", "Draw", "Don't draw");

/// "Its controller may draw a card if its power is greater than each other creature's power." Not an intervening "if"
/// (CR 603.4): the trigger always goes on the stack, and the powers are compared as it resolves (the rulings). The entering
/// creature's power is the one it has now, or the one it last had on the battlefield once it has left (CR 608.2h, 113.7a); it
/// is compared with the power of every other creature on the battlefield then, whoever controls it, and a tie lets no one draw
/// (the rulings). A creature whose power can't be determined has 0 (CR 107.2). "Its controller" is the creature's controller
/// then, or as it last existed (CR 608.2h), who chooses whether to draw and isn't offered it if they can't draw (CR 121.3); a
/// player who has left the game is asked nothing (CR 800.4a).
fn its_controller_may_draw_if_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(entered) = item.subject.object() else { return Ok(()) };
    let power = targets::power_or_last_known(g, entered);
    let greatest = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| id != entered)
        .all(|id| power > g.chars(id).power.unwrap_or(0));
    let controller = g.controller(entered);
    if greatest && g.state().in_game(controller) {
        effects::may_draw(g, controller, item.object, 1, &ASK)?;
    }
    Ok(())
}

/// "Add X mana in any combination of colors, where X is the greatest power among creatures you control" (CR 106.1b, 605.3b):
/// X is counted as the mana ability resolves, through the layers, Selvala's own power included; with none above 0 no mana is
/// added and nothing is asked (CR 107.1b, the rulings).
fn add_greatest_power_in_any_combination(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let x = greatest_power::among_creatures_you_control(g, asker.controller);
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), u32::try_from(x).unwrap_or(0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ANOTHER_CREATURE_ENTERS,
            its_controller_may_draw_if_greatest,
            "Whenever another creature enters, its controller may draw a card if its power is greater than each other creature's power.",
        ),
        mana_ability(
            cost("{G}, {T}"),
            add_by(add_greatest_power_in_any_combination),
            "{G}, {T}: Add X mana in any combination of colors, where X is the greatest power among creatures you control.",
        ),
    ],
    ..oracle::SELVALA_HEART_OF_THE_WILDS
};
