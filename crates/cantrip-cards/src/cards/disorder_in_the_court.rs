use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile X target creatures, then investigate X times." (CR 601.2b, 608.2b, 406.2): X is announced with the spell and counts its
/// targets. Those still legal as it resolves are exiled together (CR 101.4); then X separate investigations (CR 701.16a) each make
/// one Clue. The delayed triggered ability about the cards exiled (CR 603.7) is set up first, so it is the same for both halves.
fn exile_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    for _ in 0..item.x {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], exile_then_investigate),
    delayed: &[delayed_trigger(
        delayed::return_exiled_tapped_to_battlefield,
        "Return the exiled cards to the battlefield tapped under their owners' control.",
    )],
    ..oracle::DISORDER_IN_THE_COURT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
