use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const SWITCH_THIS: Question = Question::new("Switch", "switch its power and toughness until end of turn?", "", "Switch", "Leave it");

/// "You may switch this creature's power and toughness until end of turn" (CR 608.2d, 613.4d): asked of the controller as the
/// trigger resolves, and not at all once the creature has left (CR 400.7). The switch is a layer 7d effect that lasts until the
/// cleanup step (CR 611.2a), so it ends at the end of the turn.
fn may_switch_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&SWITCH_THIS))? {
        effects::switch_power_toughness_this_turn(g, item.object, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        may_switch_this,
        "Landfall \u{2014} Whenever a land you control enters, you may switch this creature's power and toughness until end of turn.",
    )],
    ..oracle::CALCITE_SNAPPER
};
