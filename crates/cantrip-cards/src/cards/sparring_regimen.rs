use cantrip_api::*;
use cantrip_mechanics::{learn, targets, triggers::{THIS_ENTERS, YOU_ATTACK}};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target attacking creature and untap it." (CR 122.1a, 701.26b, 608.2b): the counter and the untap
/// both need the one target still legal as the ability resolves; if it is not, neither happens.
fn target_attacking_creature_gets_counter_and_untaps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.untap(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, learn::learn, "When this enchantment enters, learn."),
        triggered(YOU_ATTACK, target_attacking_creature_gets_counter_and_untaps, "Whenever you attack, put a +1/+1 counter on target attacking creature and untap it.")
            .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::SPARRING_REGIMEN
};
