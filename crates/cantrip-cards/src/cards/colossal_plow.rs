use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until end of turn, you don't lose this mana as steps and
/// phases end" (CR 603.2, 119.3, 500.5): no mana ability triggered it, so it uses the stack (CR 605.1b),
/// and the mana lasts to the cleanup step.
fn add_white_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana_until_end_of_turn(item.controller, Mana::W, 3);
    g.gain_life(item.controller, 3);
    Ok(())
}

/// Crew 6 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, add_white_and_gain_life, "Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until end of turn, you don't lose this mana as steps and phases end.").produces_mana(),
        crew(6, "Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::COLOSSAL_PLOW
};
