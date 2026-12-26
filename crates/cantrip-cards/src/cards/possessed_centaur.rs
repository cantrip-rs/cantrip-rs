use cantrip_api::*;
use cantrip_mechanics::effects::destroy_first_target;
use cantrip_mechanics::statics::{grant_delayed_ability, is_black, itself_with_threshold, plus_pt};
use cantrip_mechanics::targets::creature_of_color;
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +1/+1, is black, and has \"{2}{B}, {T}: Destroy target green creature.\"";

/// Threshold (CR 207.2c) is one effect in three layers: black and no other color in the color layer (CR 105.3, 613.1e), the
/// activated ability in the ability layer (CR 613.1f) and +1/+1 in the power and toughness layer (CR 613.4c), each continuing the
/// one before it (CR 613.6).
pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}{B}, {T}"), destroy_first_target, "{2}{B}, {T}: Destroy target green creature.")
        .targets(&[creature_of_color::<{ Color::Green as u8 }>()])],
    statics: &[
        static_ability(Layer::Color, itself_with_threshold, is_black, THRESHOLD),
        static_ability(Layer::Ability, itself_with_threshold, grant_delayed_ability, THRESHOLD).continues(),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<1, 1>, THRESHOLD).continues(),
    ],
    ..oracle::POSSESSED_CENTAUR
};
