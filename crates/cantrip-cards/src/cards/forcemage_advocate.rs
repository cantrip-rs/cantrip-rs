use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target card from an opponent's graveyard to their hand. Put a +1/+1 counter on target creature." (CR 608.2b): each
/// target is judged for itself, so one that is gone does not stop the other.
fn return_card_and_add_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    let Some(creature) = targets::object(g, item, 1) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        return_card_and_add_counter,
        "{T}: Return target card from an opponent's graveyard to their hand. Put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD, targets::CREATURE])],
    ..oracle::FORCEMAGE_ADVOCATE
};
