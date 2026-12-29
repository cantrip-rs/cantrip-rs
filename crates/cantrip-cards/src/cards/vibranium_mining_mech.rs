use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "create a tapped Vibranium token" (CR 111.10w, 110.5b).
fn create_a_tapped_vibranium(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::VIBRANIUM, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, create_a_tapped_vibranium, "Whenever this Vehicle enters or attacks, create a tapped Vibranium token."),
        ability(cost("{2}"), effects::this_gets::<1, 0>, "{2}: This Vehicle gets +1/+0 until end of turn."),
        crew(2, "Crew 2"),
    ],
    ..oracle::VIBRANIUM_MINING_MECH
};

pub static EXTRA: &[&CardDef] = &[&tokens::VIBRANIUM];
