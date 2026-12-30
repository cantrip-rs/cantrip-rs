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
/// the ability resolves, of the creatures there then. "If one of those creatures has one or more variants of the listed
/// keywords (for example, hexproof from white), creatures you control gain those specific variants" (the 2020-01-24 ruling, CR 702.11d).
fn share_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let hexproof_from = creatures.iter().fold(HexproofFrom::NONE, |all, &id| all.and(g.chars(id).hexproof_from));
    instruction(g, |g| {
        effects::creatures_you_control_gain_keywords_they_have(g, item, &SHARED);
        if hexproof_from != HexproofFrom::NONE {
            for &id in &creatures {
                g.add_effect(item.object, id, EffectKind::HexproofFrom(hexproof_from), Duration::EndOfTurn);
            }
        }
    });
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
