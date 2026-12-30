use cantrip_api::*;
use cantrip_mechanics::{hand, statics, targets};
use cantrip_oracle as oracle;

/// "You may put a creature card from your hand that shares a creature type with each creature tapped this way onto the
/// battlefield" (CR 205.3m, 601.2h, 608.2h): the card shares a type with each of the two, not necessarily the same type
/// with both (the 2022-12-08 ruling); a tapped creature that has left is read as it last existed.
fn put_a_kindred_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<SubtypeSet> = g.cost_objects(item).iter().map(|&id| g.chars(id).subtypes).collect();
    hand::may_put_onto_battlefield(g, item.controller, item.object, |card| {
        card.is(CardType::Creature) && tapped.iter().all(|&types| statics::shares_creature_type(card.subtypes, types))
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // No {T} symbol, so creatures that came this turn can be tapped (CR 302.6, the ruling).
        tap_untapped(2, targets::filters::creature),
        put_a_kindred_creature_card,
        "Tap two untapped creatures you control: You may put a creature card from your hand that shares a creature type with each creature tapped this way onto the battlefield.",
    )],
    ..oracle::CRYPTIC_GATEWAY
};
