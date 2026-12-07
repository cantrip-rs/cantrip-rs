use cantrip_api::*;
use cantrip_mechanics::evolve;
use cantrip_oracle as oracle;

/// "{T}: Add {G} for each +1/+1 counter on this creature" (CR 106.4), counted as the ability resolves, possibly none.
fn add_per_plus_one_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let counters = g.obj(asker.source).counters(CounterKind::PlusOne);
    if counters > 0 {
        g.add_mana(asker.controller, Mana::G, counters as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        mana_ability(TAP, add_by(add_per_plus_one_counter), "{T}: Add {G} for each +1/+1 counter on this creature."),
    ],
    ..oracle::GYRE_SAGE
};
