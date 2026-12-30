use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, mill four cards. You gain 1 life for each creature card milled this way." (CR 701.17a, 119.3):
/// the life is counted from the cards this ability milled, and a creature card already in the graveyard does not count.
fn mill_four_and_gain_1_per_creature_card_milled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill_result(item.controller, 4).milled;
    g.end_sentence();
    let creatures = milled.iter().filter(|&&id| g.chars(id).is(CardType::Creature)).count();
    g.gain_life(item.controller, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        mill_four_and_gain_1_per_creature_card_milled,
        "When this creature enters, mill four cards. You gain 1 life for each creature card milled this way.",
    )],
    ..oracle::GORGING_VULTURE
};
