use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You and target opponent each gain control of all creatures the other controls until end of turn. Untap those creatures. Those
/// creatures gain haste until end of turn." (CR 611.2a, 611.2c, 613.1b, 702.10).
fn twist(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures = effects::you_and_opponent_swap_creatures_until_end_of_turn(g, item, opponent);
    g.end_sentence();
    g.untap_together(&creatures);
    g.end_sentence();
    effects::each_gains_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], twist),
    ..oracle::TWIST_ALLEGIANCE
};
