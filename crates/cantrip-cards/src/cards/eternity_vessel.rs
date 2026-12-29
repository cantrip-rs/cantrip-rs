use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "This artifact enters with X charge counters on it, where X is your life total" (CR 614.1c, 122.6): read as it enters, so the
/// life total its controller has then (CR 119.1). A life total of zero or less gives no counters.
fn enters_with_your_life_total_in_charge_counters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let life = g.state().player(entering.controller).life.max(0);
    entering.counters[CounterKind::Charge as usize] += life;
    Ok(())
}

/// "You may have your life total become the number of charge counters on this artifact" (CR 603.2, 119.5): the "may" is asked
/// first; the number is worked out as the ability resolves (CR 608.2h), from the artifact as it last was if it has left the
/// battlefield. Declining it changes nothing.
fn may_have_your_life_total_become_its_charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        let counters = g.obj(item.object).counters(CounterKind::Charge);
        g.set_life_total(item.controller, counters);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_your_life_total_in_charge_counters),
    abilities: &[triggered(
        LANDFALL,
        may_have_your_life_total_become_its_charge_counters,
        "Landfall \u{2014} Whenever a land you control enters, you may have your life total become the number of charge counters on this artifact.",
    )],
    ..oracle::ETERNITY_VESSEL
};
