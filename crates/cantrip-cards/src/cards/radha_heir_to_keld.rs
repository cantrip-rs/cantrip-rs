use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("AddRedRed", "add {R}{R}?", "Chosen as the ability resolves", "Add {R}{R}", "Don't add");

/// "Whenever Radha attacks, you may add {R}{R}." (CR 603.1, 603.5): the "may" is asked as the trigger resolves, and on yes the
/// two red mana go into the pool, to be spent before the declare attackers step ends (CR 500.5); on no nothing is added. An attack
/// trigger waits for no mana, so it is no mana ability and uses the stack (CR 605.1b).
fn may_add_red_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_mana(item.controller, Mana::R, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, may_add_red_red, "Whenever Radha attacks, you may add {R}{R}.").produces_mana(),
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
    ],
    ..oracle::RADHA_HEIR_TO_KELD
};
