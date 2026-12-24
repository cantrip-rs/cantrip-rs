use cantrip_api::*;
use cantrip_mechanics::{effects, protection, statics, targets};
use cantrip_oracle as oracle;

/// The named keywords "the same is true for", landwalk and protection apart.
const SHARED: [Keyword; 6] =
    [Keyword::Flying, Keyword::Fear, Keyword::FirstStrike, Keyword::DoubleStrike, Keyword::Haste, Keyword::Trample];

/// "As long as a card exiled with this creature has flying, this creature has flying. The same is true for ..." (CR 613.1f,
/// 607.3): each of those abilities that any card exiled with it has in exile. Of landwalk and protection it has every kind
/// those cards have (the 2008-08-01 ruling; CR 702.14a, 702.16a).
fn has_what_the_exiled_cards_have(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for card in view.exiled_with(view.linked_to(source)) {
        let theirs = view.chars(card);
        for keyword in SHARED.into_iter().chain(Keyword::ALL_LANDWALKS) {
            if theirs.keywords.has(keyword) {
                chars.keywords = chars.keywords.with(keyword);
            }
        }
        protection::gain_every_protection_of(view, card, chars);
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), effects::exile_first_target_with_this, "Imprint \u{2014} {1}: Exile target creature card from your graveyard.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        has_what_the_exiled_cards_have,
        "As long as a card exiled with this creature has flying, this creature has flying. The same is true for fear, first strike, double strike, haste, landwalk, protection, and trample.",
    )],
    ..oracle::DEATH_MASK_DUPLICANT
};
