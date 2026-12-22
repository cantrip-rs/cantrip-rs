use cantrip_api::*;
use cantrip_mechanics::{blitz, tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_tapped_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ROGUE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, create_a_tapped_rogue, "When this creature dies, create a tapped 2/2 black Rogue creature token."),
    ],
    ways: &[blitz::way(mana("{3}{B}"), "Blitz {3}{B}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::GIRDER_GOONS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROGUE];
