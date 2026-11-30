use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Any number of target nonland permanents you control phase out." (CR 115.1a, 601.2c: any number of them, none included,
/// chosen as it is cast.) The targets still legal as it resolves (CR 608.2b) phase out together, and with them, indirectly,
/// whatever is attached to them (CR 702.26b, 702.26g); they phase in during your next untap step (CR 502.1). Convoke is the
/// core's, read from the card's JSON (CR 702.51a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    g.phase_out(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to(TargetSpec::ANY_NUMBER, targets::nonland_permanent_you_control_filter)], effect),
    ..oracle::CLEVER_CONCEALMENT
};
