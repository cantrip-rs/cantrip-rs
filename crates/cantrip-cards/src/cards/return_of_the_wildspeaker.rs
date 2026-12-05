use cantrip_api::*;
use cantrip_mechanics::effects::{self, pump_creatures_where};
use cantrip_mechanics::greatest_power;
use cantrip_oracle as oracle;

/// "Draw cards equal to the greatest power among non-Human creatures you control." The powers are read as the spell
/// resolves (CR 608.2h, 208.1), of the creatures its controller controls then that are not Humans - "Human" read through
/// the words of this card's text (CR 205.3m, 612.2). With no such creature, or none with a power above 0, it draws nothing
/// (CR 107.1b).
fn draw_for_greatest_non_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let greatest = greatest_power::among_creatures_you_control_where(g, item.controller, |c| !c.has_subtype(human));
    effects::draw(g, item, u32::try_from(greatest).unwrap_or(0))
}

/// "Non-Human creatures you control get +3/+3 until end of turn" (CR 611.2c): the non-Human creatures its controller controls
/// as it resolves, in one instruction, and none that enters or stops being a Human later.
fn non_humans_get_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let human = g.words(item.object).subtype(Subtype::Human);
    pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && !q.chars(id).has_subtype(human), 3, 3);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(draw_for_greatest_non_human, "Draw cards equal to the greatest power among non-Human creatures you control."),
    mode(non_humans_get_three, "Non-Human creatures you control get +3/+3 until end of turn."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::RETURN_OF_THE_WILDSPEAKER
};
