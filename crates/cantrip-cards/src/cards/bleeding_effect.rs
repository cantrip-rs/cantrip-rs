use cantrip_api::*;
use cantrip_mechanics::{keywords_they_have, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// The keywords the text names, in its order.
const NAMED_KEYWORDS: Keywords = Keywords::of(&[
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Hexproof,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
]);

/// "Creatures you control gain flying until end of turn if a creature card in your graveyard has flying. The same is true for ..."
/// (CR 404.1, 611.2c): each named keyword a creature card in your graveyard has as this resolves is given to the creatures you control
/// then, and to none that enters later. A variant of one is given as that variant (the ruling).
fn gain_keywords_of_creature_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let found = keywords_they_have::of_creature_cards_in_graveyard(g, item.controller, NAMED_KEYWORDS);
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            keywords_they_have::gain_until_end_of_turn(g, item.object, id, found);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        gain_keywords_of_creature_cards_in_your_graveyard,
        "At the beginning of combat on your turn, creatures you control gain flying until end of turn if a creature card in your graveyard has flying. The same is true for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.",
    )],
    ..oracle::BLEEDING_EFFECT
};
