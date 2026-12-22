use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_rhino_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RHINO_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<3>, "When this creature enters, you gain 3 life."),
        triggered(triggers::THIS_DIES, create_a_rhino_warrior, "When this creature dies, create a 4/4 green Rhino Warrior creature token."),
    ],
    ways: &[blitz::way(mana("{4}{G}{G}"), "Blitz {4}{G}{G}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::WORKSHOP_WARCHIEF
};

pub static EXTRA: &[&CardDef] = &[&tokens::RHINO_WARRIOR];
