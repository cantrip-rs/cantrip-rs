use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Untap target creature. After this main phase, there is an additional combat phase followed by an additional main phase"
/// (CR 701.26b, 500.8): any creature, whoever controls it and whether or not it attacked.
fn untap_and_add_phases(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_targets(g, item)?;
    g.end_sentence();
    effects::add_combat_and_main_after_this_main_phase(g);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], untap_and_add_phases),
    ways: &[flashback::way(cost("{2}{R}"), "Flashback {2}{R}")],
    ..oracle::SEIZE_THE_DAY
};
