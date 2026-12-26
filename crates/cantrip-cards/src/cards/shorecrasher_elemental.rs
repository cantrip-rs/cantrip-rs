use cantrip_api::*;
use cantrip_mechanics::{choose, megamorph, pump};
use cantrip_oracle as oracle;

/// "Exile this creature, then return it to the battlefield face down under its owner's control" (CR 400.7, 708.3): a new object, a plain
/// face-down 2/2 its megamorph cost can turn up. Every card of a merged one comes back (CR 731.3c), each under its own owner's control.
fn exile_it_and_return_it_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&[item.object]);
    let cards: Vec<(ObjectId, PlayerId)> =
        exiled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).map(|card| (card, g.obj(card).owner)).collect();
    g.put_all_onto_battlefield_face_down_under(&cards, FaceDown::Bare)?;
    Ok(())
}

/// "This creature gets +1/-1 or -1/+1 until end of turn" (CR 608.2d): which is chosen as the ability resolves (the ruling), and not once it
/// has left the battlefield.
fn plus_one_minus_one_or_the_reverse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) {
        return Ok(());
    }
    let (power, toughness) = [(1, -1), (-1, 1)][usize::from(choose::option(g, item.controller, item.object, item.ability.card, 0..2)?)];
    pump(g, item.object, item.object, power, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{4}{U}")), "Megamorph {4}{U}")],
    abilities: &[
        ability(cost("{U}"), exile_it_and_return_it_face_down, "{U}: Exile this creature, then return it to the battlefield face down under its owner's control."),
        ability(cost("{1}"), plus_one_minus_one_or_the_reverse, "{1}: This creature gets +1/-1 or -1/+1 until end of turn."),
    ],
    labels: &["+1/-1", "-1/+1"],
    ..oracle::SHORECRASHER_ELEMENTAL
};
