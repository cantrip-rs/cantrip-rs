use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "For as long as that creature is enchanted" (CR 303.4b, 611.2b): any Aura will do, whoever controls it, and one after another so
/// long as it is never without one. This creature leaving or changing hands doesn't matter (the ruling).
fn is_enchanted(q: &dyn Query, e: &ContinuousEffect) -> bool {
    targets::is_enchanted(q, e.affected)
}

/// "Gain control of target creature for as long as ..." (CR 613.1b): nothing of a creature that isn't enchanted as this resolves (CR
/// 611.2b).
fn take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::AsLongAs(g.card_id(&CARD), 0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, take, "{T}: Gain control of target creature for as long as that creature is enchanted.").targets(&[targets::CREATURE])],
    lasting: &[Lasting { text: "that creature is enchanted", holds: is_enchanted }],
    ..oracle::ROOTWATER_MATRIARCH
};
