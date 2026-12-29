use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature or Vehicle. Untap it." (CR 122.1, 701.26): a Vehicle need not be crewed to be the target.
fn put_a_plus_one_counter_and_untap_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(permanent, CounterKind::PlusOne, 1);
    g.end_sentence();
    g.untap(permanent);
    Ok(())
}

/// "Choose one —" (CR 700.2): each mode has its own target (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(put_a_plus_one_counter_and_untap_it, "Put a +1/+1 counter on target creature or Vehicle. Untap it.").targets(&[targets::CREATURE_OR_VEHICLE]),
    mode(effects::return_first_target_to_hand, "Return target permanent you control to its owner's hand.").targets(&[targets::PERMANENT_YOU_CONTROL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::LIGHT_THE_WAY };
