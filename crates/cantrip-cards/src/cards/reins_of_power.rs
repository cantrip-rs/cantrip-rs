use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap all creatures you control and all creatures target opponent controls. You and that opponent each gain control of all creatures
/// the other controls until end of turn. Those creatures gain haste until end of turn." (CR 611.2a, 611.2c, 613.1b, 702.10).
fn seize_the_reins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let tapped: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| [item.controller, opponent].contains(&g.controller(id)))
        .collect();
    g.untap_together(&tapped);
    g.end_sentence();
    let creatures = effects::you_and_opponent_swap_creatures_until_end_of_turn(g, item, opponent);
    g.end_sentence();
    effects::each_gains_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], seize_the_reins),
    ..oracle::REINS_OF_POWER
};
