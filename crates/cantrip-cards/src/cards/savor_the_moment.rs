use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Take an extra turn after this one. Skip the untap step of that turn" (CR 500.7, 614.10): the untap step is skipped for the whole
/// turn, an additional one too (CR 500.8). The skip is for the turn made here, whichever turns come before it, and is gone with it if that
/// turn is skipped.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(turn) = g.add_extra_turn(item.controller) {
        g.skip_every(item, item.controller, SkippedPart::UntapStep, Duration::EndOfExtraTurn(turn));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::SAVOR_THE_MOMENT
};
