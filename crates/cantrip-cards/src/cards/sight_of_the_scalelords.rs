use cantrip_api::*;
use cantrip_mechanics::{effects::gain_until_end_of_turn, pump, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Creatures you control with toughness 4 or greater get +2/+2 and gain vigilance until end of turn" (CR 611.2c): the set is chosen
/// once, as this resolves, and all of it gets both.
fn big_creatures_get_two_and_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).toughness.is_some_and(|t| t >= 4))
        .collect();
    instruction(g, |g| {
        for id in creatures {
            pump(g, item.object, id, 2, 2);
            gain_until_end_of_turn(g, item.object, id, Keyword::Vigilance);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        big_creatures_get_two_and_vigilance,
        "At the beginning of combat on your turn, creatures you control with toughness 4 or greater get +2/+2 and gain vigilance until end of turn.",
    )],
    ..oracle::SIGHT_OF_THE_SCALELORDS
};
