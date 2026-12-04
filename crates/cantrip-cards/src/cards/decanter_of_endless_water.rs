use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You have no maximum hand size" (CR 402.2, 514.1): a play rule for the Decanter's controller alone, so the cleanup step
/// makes the other player discard down to seven still. "{T}: Add one mana of any color" is a mana ability (CR 605.1a); the
/// Decanter is no creature, so it can be tapped the turn it enters (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::DECANTER_OF_ENDLESS_WATER
};
