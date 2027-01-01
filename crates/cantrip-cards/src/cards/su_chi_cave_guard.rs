use cantrip_api::*;
use cantrip_mechanics::triggers::{self, ward};
use cantrip_oracle as oracle;

/// "Add eight {C}. Until end of turn, you don't lose this mana as steps and phases end." (CR 106.4, 500.5): a dies trigger, not a
/// mana ability (CR 605.1b), so it uses the stack.
fn add_eight_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana_until_end_of_turn(item.controller, Mana::C, 8);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)"),
        triggered(
            triggers::THIS_DIES,
            add_eight_colorless,
            "When this creature dies, add eight {C}. Until end of turn, you don't lose this mana as steps and phases end.",
        ),
    ],
    ..oracle::SU_CHI_CAVE_GUARD
};
