use cantrip_api::*;
use cantrip_mechanics::statics::{have_deathtouch, your_of_subtype};
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

const MAY_CREATE_A_RAT: Question =
    Question::new("CreateToken", "create a 1/1 black Rat creature token?", "A 1/1 black Rat creature token", "Create a Rat", "Don't");

/// "You may create a 1/1 black Rat creature token." (CR 603.5, 608.2d, 111.1)
fn may_create_a_rat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_CREATE_A_RAT))? {
        tokens::create(g, item.controller, &tokens::RAT, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_creature_dies),
        may_create_a_rat,
        "Whenever another nontoken creature dies, you may create a 1/1 black Rat creature token.",
    )],
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Rat) }>, have_deathtouch, "Rats you control have deathtouch.")],
    ..oracle::OGRE_SLUMLORD
};

/// The Rat token it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
