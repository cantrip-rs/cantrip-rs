use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "−9: Tap all permanents target opponent controls. That player skips their next untap step." (CR 500.11, 614.10).
fn tap_all_and_skip_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let permanents = g.permanents_of(player);
    g.tap_together(&permanents);
    g.skip_next(item, player, SkippedPart::UntapStep);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::gain_life_then_draw::<2, 1>, "+1: You gain 2 life and draw a card."),
        ability(loyalty(-1), effects::tap_and_keep_tapped, "\u{2212}1: Tap target creature. It doesn't untap during its controller's next untap step.").targets(&[targets::CREATURE]),
        ability(loyalty(-9), tap_all_and_skip_untap, "\u{2212}9: Tap all permanents target opponent controls. That player skips their next untap step.").targets(&[targets::OPPONENT]),
    ],
    ..oracle::DOVIN_ARCHITECT_OF_LAW
};
