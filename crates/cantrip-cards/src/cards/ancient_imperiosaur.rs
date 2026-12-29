use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This creature enters with two +1/+1 counters on it for each creature that convoked it." (CR 614.1c, 702.51c): counted as it enters,
/// every creature that convoked the spell counts, even one that has since left the battlefield (Knight-Errant of Eos's ruling, read
/// through the convoke history).
fn two_counters_for_each_convoker(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let convokers = g.history().convoked(entering.object).count() as i32;
    entering.counters[CounterKind::PlusOne as usize] += 2 * convokers;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(two_counters_for_each_convoker),
    abilities: &[triggers::ward::<2>("Ward {2}")],
    ..oracle::ANCIENT_IMPERIOSAUR
};
