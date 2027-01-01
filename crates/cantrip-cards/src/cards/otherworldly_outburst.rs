use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 3/2 colorless Eldrazi Horror creature token" (CR 111.4), by the spell's controller.
fn create_eldrazi_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELDRAZI_HORROR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], delayed::target_creature_gets_plus_power_and_a_delayed_ability_for_when_it_dies::<1>),
    delayed: &[triggered(triggers::THIS_DIES, create_eldrazi_horror, "When that creature dies this turn, create a 3/2 colorless Eldrazi Horror creature token.")],
    ..oracle::OTHERWORLDLY_OUTBURST
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_HORROR];
