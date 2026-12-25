use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature gets +2/+2 until end of turn. You skip your next untap step" (CR 611.2, 614.10): the skip is no part of the cost, so
/// it is made as the ability resolves, whether or not Avizoa is still there to grow.
fn grow_and_skip_your_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<2, 2>(g, item)?;
    g.end_sentence();
    g.skip_next(item, item.controller, SkippedPart::UntapStep);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{0}"),
        grow_and_skip_your_next_untap_step,
        "{0}: This creature gets +2/+2 until end of turn. You skip your next untap step. Activate only once each turn.",
    )
    .once_each_turn()],
    ..oracle::AVIZOA
};
