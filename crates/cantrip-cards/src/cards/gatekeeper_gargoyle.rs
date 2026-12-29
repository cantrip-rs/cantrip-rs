use cantrip_api::*;
use cantrip_mechanics::permanents_with_subtype_you_control;
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it for each Gate you control" (CR 614.1c, 122.6): the Gates its controller controls
/// as it enters, a Gate of any card type included. "Gate" is read through the card's own words (CR 612.2).
fn enters_with_a_counter_for_each_gate_you_control(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let gate = g.words(entering.object).subtype(Subtype::Gate);
    entering.counters[CounterKind::PlusOne as usize] += permanents_with_subtype_you_control(g, entering.controller, gate) as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_gate_you_control),
    ..oracle::GATEKEEPER_GARGOYLE
};
