use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history::creatures_died_this_turn;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES;
use cantrip_oracle as oracle;

/// "Nontoken creatures you control enter with an additional +1/+1 counter on them for each creature that died under your control
/// this turn" (CR 614.1c, 122.6, 700.4): a replacement of a nontoken creature entering under Gorma's controller, counted from the
/// history as it is applied. Gorma's own entering is not affected: this replacement works only while Gorma is on the battlefield, so
/// it is not yet working as Gorma enters (CR 614.12; the ruling says creatures entering with Gorma are not affected either).
fn applies(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && !q.obj(z.object).token
            && q.chars(z.object).is(CardType::Creature)
            && creatures_died_this_turn(q, Some(asker.controller)) > 0)
}

fn apply(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += creatures_died_this_turn(q, Some(asker.controller)) as i32;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_DIES,
        effects::plus_one_counter_on_this,
        "Whenever another creature you control dies, put a +1/+1 counter on Gorma.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        applies,
        apply,
        "Nontoken creatures you control enter with an additional +1/+1 counter on them for each creature that died under your control this turn.",
    )],
    ..oracle::GORMA_THE_GULLET
};
