use cantrip_api::*;
use cantrip_mechanics::{keywords_they_have, statics};
use cantrip_oracle as oracle;

/// The keywords the ability names, in its printed order.
const NAMED_KEYWORDS: Keywords = Keywords::of(&[
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Haste,
    Keyword::Hexproof,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
]);

/// "If a creature card with flying was exiled with this creature's delve ability, this creature has flying. The same is true for ..." (CR
/// 613.1f, 607.2q): each named keyword a creature card its delve exiled has in exile, or last had there: "was exiled" is about the past, so
/// one that has since left exile gives them still (the owner's ruling, 2026-12-29). A variant of
/// one is had as that variant (the ruling).
fn has_the_keywords_of_the_delved_creature_cards(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for card in view.exiled_to_cast(view.linked_to(source)) {
        let theirs = view.chars(card);
        if theirs.is(CardType::Creature) {
            keywords_they_have::has_those_of(&theirs, NAMED_KEYWORDS, chars);
        }
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        has_the_keywords_of_the_delved_creature_cards,
        "If a creature card with flying was exiled with this creature's delve ability, this creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, reach, trample, and vigilance.",
    )],
    ..oracle::SOULFLAYER
};
