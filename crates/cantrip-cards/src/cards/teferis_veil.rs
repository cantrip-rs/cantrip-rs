use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Whenever a creature you control attacks, it phases out at end of combat.";

/// "It phases out at end of combat" (CR 511.2, 603.7): the attacker the ability is about, whoever controls it by then.
fn at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_end_of_combat(g, item, 0, item.subject);
    Ok(())
}

fn it_phases_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attacker) = item.subject.object() {
        g.phase_out(&[attacker]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::CREATURE_YOU_CONTROL_ATTACKS, at_end_of_combat, TEXT)],
    delayed: &[delayed_trigger(it_phases_out, TEXT)],
    ..oracle::TEFERIS_VEIL
};
