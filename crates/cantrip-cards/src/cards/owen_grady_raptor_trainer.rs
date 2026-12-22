use cantrip_api::*;
use cantrip_mechanics::{choose, lands, partner_with, targets};
use cantrip_oracle as oracle;

const COUNTERS: [CounterKind; 4] = [CounterKind::Reach, CounterKind::Menace, CounterKind::Trample, CounterKind::Haste];

/// "Put your choice of a reach, menace, trample, or haste counter on target Dinosaur" (CR 122.1b, 608.2d): the kind is chosen as the
/// ability resolves, not as it is activated.
fn put_the_counter_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(dinosaur) = targets::object(g, item, 0) else { return Ok(()) };
    let picked = choose::one_of(g, item.controller, item.object, COUNTERS.iter().copied().map(Label::Counter).collect())?;
    g.add_counters(dinosaur, COUNTERS[picked as usize], 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Blue, Loyal Raptor", "Partner with Blue, Loyal Raptor"),
        ability(
            TAP,
            put_the_counter_you_choose,
            "{T}: Put your choice of a reach, menace, trample, or haste counter on target Dinosaur. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Dinosaur) }>)]),
    ],
    ..oracle::OWEN_GRADY_RAPTOR_TRAINER
};
