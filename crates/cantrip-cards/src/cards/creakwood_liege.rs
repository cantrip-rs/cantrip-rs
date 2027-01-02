use cantrip_api::*;
use cantrip_mechanics::{effects, statics, tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

const MAY_CREATE_A_WORM: Question = Question::new(
    "CreateToken",
    "create a 1/1 black and green Worm creature token?",
    "A 1/1 black and green Worm creature token",
    "Create a Worm",
    "Don't",
);

/// "You may create a 1/1 black and green Worm creature token" (CR 111.4, 608.2d): the token is made only if the controller says
/// yes as the ability resolves.
fn may_create_a_worm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_CREATE_A_WORM))? {
        tokens::create(g, item.controller, &tokens::BLACK_AND_GREEN_WORM, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Black as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other black creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Green as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other green creatures you control get +1/+1.",
        ),
    ],
    abilities: &[triggered(YOUR_UPKEEP, may_create_a_worm, "At the beginning of your upkeep, you may create a 1/1 black and green Worm creature token.")],
    ..oracle::CREAKWOOD_LIEGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_AND_GREEN_WORM];
