use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The Adventure (CR 716), Dig Deep: "Choose target creature. Mill four cards, then put a +1/+1 counter on that creature for each
/// creature card milled this way." The target is chosen as the spell is cast (CR 601.2c); if it is no longer legal as the spell
/// resolves, the spell has no legal target left and does not resolve (CR 608.2b), so nothing is milled. The count is the creature
/// cards among the cards this mill actually moved: a library with fewer than four cards mills what it has, and a milled
/// noncreature card counts for nothing (CR 701.17a, 608.2c).
fn dig_deep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    let milled = g.mill_result(item.controller, 4).milled;
    let creatures = milled.iter().filter(|&&card| g.chars(card).is(CardType::Creature)).count() as i32;
    g.add_counters(object, CounterKind::PlusOne, creatures);
    Ok(())
}

pub static DIG_DEEP: CardDef = CardDef { spell: spell(&[targets::CREATURE], dig_deep), ..oracle::DIG_DEEP };

pub static CARD: CardDef = CardDef {
    adventure: Some(&DIG_DEEP),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<3>, "When this creature enters, you gain 3 life.")],
    ..oracle::COLOSSAL_BADGER
};

pub static EXTRA: &[&CardDef] = &[&DIG_DEEP];
