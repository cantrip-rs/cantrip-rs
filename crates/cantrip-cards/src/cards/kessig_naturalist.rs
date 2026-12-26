use cantrip_api::*;
use cantrip_mechanics::{choose_colors, statics, triggers};
use cantrip_oracle as oracle;

const RED_OR_GREEN: ColorSet = ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0);

/// "Add {R} or {G}. Until end of turn, you don't lose this mana as steps and phases end." (CR 106.1b, 500.5): its controller names
/// the color as the ability resolves, and that one mana stays until the turn ends or it is spent.
fn add_red_or_green_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for color in choose_colors(g, item.controller, item.object, RED_OR_GREEN, 1)? {
        g.add_mana_until_end_of_turn(item.controller, color.mana(), 1);
    }
    Ok(())
}

/// "Whenever this creature attacks" (CR 508.1m), which both faces print. It uses the stack: it is no mana ability, since it doesn't
/// trigger from activating one (CR 605.1b).
const ATTACKS: AbilityDef = triggered(
    triggers::THIS_ATTACKS,
    add_red_or_green_until_end_of_turn,
    "Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as steps and phases end.",
)
.produces_mana();

/// The nightbound face, Lord of the Ulvenwald: "Other Wolves and Werewolves you control get +1/+1." (CR 613.4c).
pub static BACK: CardDef = CardDef {
    abilities: &[ATTACKS],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_wolves_and_werewolves_you_control,
        statics::plus_pt::<1, 1>,
        "Other Wolves and Werewolves you control get +1/+1.",
    )],
    ..oracle::LORD_OF_THE_ULVENWALD
};

/// The daybound face, Kessig Naturalist.
pub static CARD: CardDef = CardDef { abilities: &[ATTACKS], back: Some(&BACK), ..oracle::KESSIG_NATURALIST };
