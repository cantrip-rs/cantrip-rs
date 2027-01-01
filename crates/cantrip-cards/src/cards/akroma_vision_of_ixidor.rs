use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// The core keywords the ability names, in its printed order. Hexproof, protection and partner are read by `keywords_named`, having
/// variants no one keyword covers.
const NAMED_KEYWORDS: [Keyword; 11] = [
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Haste,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
];

/// Whether a rules text has a line that is partner, "partner with [name]" or "partner\u{2014}[text]", its reminder text or not. "Choose a
/// Background" and "Doctor's companion" are partner abilities that "partner" does not refer to (CR 702.124n).
fn prints_partner(text: &str) -> bool {
    text.lines().any(|line| {
        let ability = line.split('(').next().unwrap_or_default().trim();
        ability == "Partner" || ability.starts_with("Partner with ") || ability.starts_with("Partner\u{2014}")
    })
}

/// How many of the keywords the ability names a creature has. One it has twice, or in several variants (protection from black and from
/// red), counts once (the ruling), and "hexproof from [quality]" is hexproof (CR 702.11e). Partner does nothing in a game (CR
/// 702.124a), so it is read off the texts the permanent has, unless it has lost its abilities.
fn keywords_named(g: &dyn Game, creature: ObjectId) -> i32 {
    let chars = g.chars(creature);
    let core = NAMED_KEYWORDS.iter().filter(|&&keyword| chars.has(keyword)).count() as i32;
    let hexproof = chars.has(Keyword::Hexproof) || !chars.hexproof_from.is_empty();
    let partner = !g.lost_all_abilities(creature)
        && g.card_table().texts(g.state(), g.obj(creature)).any(|card| prints_partner(g.card(card).text));
    // Trample over planeswalkers is a variant of trample (CR 702.19c): with both, trample counts once.
    let variant_alone = chars.has(Keyword::TrampleOverPlaneswalkers) && !chars.has(Keyword::Trample);
    core + i32::from(variant_alone) + i32::from(hexproof) + i32::from(chars.has_protection()) + i32::from(partner)
}

/// "Until end of turn, each other creature you control gets +1/+1 if it has flying, +1/+1 if it has first strike, and so on ..." (CR
/// 608.2h, 611.2c): the creatures and the keywords each has are the ones as this resolves; what changes later changes no bonus.
fn others_get_plus_one_for_each_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bonuses: Vec<(ObjectId, i32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .map(|id| (id, keywords_named(g, id)))
        .collect();
    instruction(g, |g| {
        for &(creature, n) in &bonuses {
            pump(g, item.object, creature, n, n);
        }
    });
    Ok(())
}

// "Partner" (CR 702.124a) modifies the rules for deck construction and does nothing in play: the deck rules read it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        others_get_plus_one_for_each_keyword,
        "At the beginning of each combat, until end of turn, each other creature you control gets +1/+1 if it has flying, +1/+1 if it has first strike, and so on for double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, vigilance, and partner.",
    )],
    ..oracle::AKROMA_VISION_OF_IXIDOR
};
