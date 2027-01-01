use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each +1/+1 counter on creatures you control." (CR 601.2f, 118.7, 602.2b): generic
/// mana only.
fn cheaper_per_plus_one_counter(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let counters: i32 = q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).map(|id| q.obj(id).counters(CounterKind::PlusOne)).sum();
    CostDelta::less(counters as u32)
}

/// Vigilance is a core keyword. "{5}{G}, {T}: Draw a card."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{G}").and(TAP),
        |g, item| effects::draw(g, item, 1),
        "{5}{G}, {T}: Draw a card. This ability costs {1} less to activate for each +1/+1 counter on creatures you control.",
    )
    .cost_change(cheaper_per_plus_one_counter)],
    ..oracle::DEEPWOOD_DENIZEN
};
