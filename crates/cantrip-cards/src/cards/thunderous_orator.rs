use cantrip_api::*;
use cantrip_mechanics::{keywords_they_have, triggers};
use cantrip_oracle as oracle;

/// The keywords the Orator's attack trigger checks for, in the order its text gives them after flying (CR 702). Vigilance is
/// printed on the Orator and is not one of them.
const NAMED_KEYWORDS: Keywords = Keywords::of(&[
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Trample,
]);

/// "Whenever this creature attacks, it gains flying until end of turn if you control a creature with flying. The same is true for first
/// strike, double strike, deathtouch, indestructible, lifelink, menace, and trample." (CR 508.1m, 611.2a, 608.2c). Each keyword is
/// checked as the ability resolves, against the creatures you control then, so the grants are all one instruction (CR 608.2c); a variant
/// of one is gained as that variant (`keywords_they_have`).
fn gains_each_keyword_you_control_a_creature_with(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let found = keywords_they_have::of_creatures_controlled_by(g, item.controller, NAMED_KEYWORDS);
    keywords_they_have::gain_until_end_of_turn(g, item.object, item.object, found);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        gains_each_keyword_you_control_a_creature_with,
        "Whenever this creature attacks, it gains flying until end of turn if you control a creature with flying. The same is true for first strike, double strike, deathtouch, indestructible, lifelink, menace, and trample.",
    )],
    ..oracle::THUNDEROUS_ORATOR
};
