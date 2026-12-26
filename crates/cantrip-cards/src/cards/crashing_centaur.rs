use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{have_shroud, itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has shroud.";

/// Threshold (CR 207.2c) is one effect in two layers: shroud in the ability layer (CR 613.1f), then +2/+2 in the power and
/// toughness layer (CR 613.4c), which continues it (CR 613.6). The first ability has no target, so shroud (CR 702.18a) doesn't
/// stop it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(discard_cards(1)),
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Trample),
        "{G}, Discard a card: This creature gains trample until end of turn.",
    )],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, have_shroud, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<2, 2>, THRESHOLD).continues(),
    ],
    ..oracle::CRASHING_CENTAUR
};
