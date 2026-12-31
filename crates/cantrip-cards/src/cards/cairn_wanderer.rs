use cantrip_api::*;
use cantrip_mechanics::{graveyards, protection, statics};
use cantrip_oracle as oracle;

/// The keywords the ability names, in its printed order, landwalk and protection apart, trample over planeswalkers beside the
/// trample it is a variant of (CR 702.19c, the ruling on Bleeding Effect).
const NAMED_KEYWORDS: [Keyword; 12] = [
    Keyword::Flying,
    Keyword::Fear,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Haste,
    Keyword::Lifelink,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::TrampleOverPlaneswalkers,
    Keyword::Shroud,
    Keyword::Vigilance,
];

/// "As long as a creature card with flying is in a graveyard, this creature has flying. The same is true for ..." (CR 604.1, 613.1f):
/// what the creature cards in every graveyard have there. Of landwalk and protection it has every kind those cards have (CR 702.14a,
/// 702.16a).
fn has_the_keywords_of_creature_cards_in_graveyards(view: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    for card in graveyards::cards_in_graveyards(view.state()) {
        let theirs = view.chars(card);
        if !theirs.is(CardType::Creature) {
            continue;
        }
        for keyword in NAMED_KEYWORDS.into_iter().chain(Keyword::ALL_LANDWALKS) {
            if theirs.keywords.has(keyword) {
                chars.keywords = chars.keywords.with(keyword);
            }
        }
        protection::gain_every_protection_of(view, card, chars);
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        has_the_keywords_of_creature_cards_in_graveyards,
        "As long as a creature card with flying is in a graveyard, this creature has flying. The same is true for fear, first strike, double strike, deathtouch, haste, landwalk, lifelink, protection, reach, trample, shroud, and vigilance.",
    )],
    ..oracle::CAIRN_WANDERER
};
