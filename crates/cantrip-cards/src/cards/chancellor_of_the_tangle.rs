use cantrip_api::*;
use cantrip_mechanics::opening_hand;
use cantrip_oracle as oracle;

/// Not a mana ability (CR 605.1b: it doesn't trigger from one), so it uses the stack.
fn add_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::G, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_your_first_main_phase),
    delayed: &[delayed_trigger(add_green, "at the beginning of your first main phase of the game, add {G}.")],
    ..oracle::CHANCELLOR_OF_THE_TANGLE
};
