use cantrip_api::*;
use cantrip_mechanics::{effects, keywords_they_have, protection, statics, targets};
use cantrip_oracle as oracle;

/// The named keywords "the same is true for", protection apart; landwalk is every kind (CR 702.14a).
const SHARED: Keywords = Keywords(
    Keywords::LANDWALKS.0
        | Keywords::of(&[Keyword::Flying, Keyword::Fear, Keyword::FirstStrike, Keyword::DoubleStrike, Keyword::Haste, Keyword::Trample]).0,
);

/// "As long as a card exiled with this creature has flying, this creature has flying. The same is true for ..." (CR 613.1f,
/// 607.3): each of those abilities that any card exiled with it has in exile. Of landwalk and protection it has every kind
/// those cards have (the 2004-12-01 ruling; CR 702.14a, 702.16a).
fn has_what_the_exiled_cards_have(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for card in view.exiled_with(view.linked_to(source)) {
        keywords_they_have::has_those_of(&view.chars(card), SHARED, chars);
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
