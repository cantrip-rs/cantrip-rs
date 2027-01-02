use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateToken", "create a 1/1 white Kithkin Soldier creature token?", "", "Create it", "Don't create it");

/// "You may create a 1/1 white Kithkin Soldier creature token" (CR 608.2d, 111.1): asked as the ability resolves.
fn may_create_a_kithkin_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &tokens::KITHKIN_SOLDIER, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_create_a_kithkin_soldier,
            "When this creature enters, if you control two or more Plains, you may create a 1/1 white Kithkin Soldier creature token.",
        )
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Plains) }>),
        triggered(
            triggers::THIS_ENTERS,
            effects::may_put_a_minus_one_counter_on_target,
            "When this creature enters, if you control two or more Swamps, you may put a -1/-1 counter on target creature.",
        )
        .targets(&[targets::CREATURE])
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Swamp) }>),
    ],
    ..oracle::GWYLLION_HEDGE_MAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::KITHKIN_SOLDIER];
