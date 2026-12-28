use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Support 2. Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn." (CR
/// 701.41a, 613.1b, 611.2a): the first slot is support's "each of up to two target creatures", which get their counters together,
/// and the second the creature taken; one creature may be in both (CR 601.2c). Each target is judged once, as the spell begins
/// to resolve, and an illegal one is passed over by its own part only (CR 608.2b). `support::support` does not fit: it supports
/// every target of the spell, the one to be taken too.
fn support_two_then_steal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let supported: Vec<(ObjectId, CounterKind, i32)> = g
        .state()
        .spec_targets(item, 0)
        .filter_map(|slot| targets::object(g, item, slot))
        .map(|creature| (creature, CounterKind::PlusOne, 1))
        .collect();
    let taken = g.state().spec_targets(item, 1).find_map(|slot| targets::object(g, item, slot));
    g.add_counters_together(&supported);
    g.end_sentence();
    if let Some(creature) = taken {
        effects::gain_control_of_untap_haste(g, item, creature, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2), targets::CREATURE], support_two_then_steal),
    ..oracle::PRESS_INTO_SERVICE
};
