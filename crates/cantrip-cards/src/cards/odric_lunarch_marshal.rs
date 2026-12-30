use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The abilities the text lists, in its order.
const SHARED: [Keyword; 13] = [
    Keyword::FirstStrike,
    Keyword::Flying,
    Keyword::Deathtouch,
    Keyword::DoubleStrike,
    Keyword::Haste,
    Keyword::Hexproof,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Skulk,
    Keyword::Trample,
    Keyword::Vigilance,
];

/// "Creatures you control gain [each ability] until end of turn if a creature you control has [it]" (CR 611.2a, 611.2c): read once as
/// the ability resolves, of the creatures there then.
fn share_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain_keywords_they_have(g, item, &SHARED);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        share_abilities,
        "At the beginning of each combat, creatures you control gain first strike until end of turn if a creature you control has first strike. The same is true for flying, deathtouch, double strike, haste, hexproof, indestructible, lifelink, menace, reach, skulk, trample, and vigilance.",
    )],
    ..oracle::ODRIC_LUNARCH_MARSHAL
};
