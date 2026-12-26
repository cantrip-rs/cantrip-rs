use cantrip_api::*;
use cantrip_mechanics::combat::cant_be_blocked_by_subtype;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +3/+0 and attacks each combat if able.";

/// "This creature can't be blocked by Walls" is asked of each block (CR 509.1b). Threshold (CR 207.2c) is one effect: the attack
/// requirement (CR 508.1d), then +3/+0 in the power and toughness layer (CR 613.4c), which continues it (CR 613.6).
pub static CARD: CardDef = CardDef {
    block_rules: &[cant_be_blocked_by_subtype::<{ lands::sub(Subtype::Wall) }>],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, attacks_each_combat_if_able, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<3, 0>, THRESHOLD).continues(),
    ],
    ..oracle::OTARIAN_JUGGERNAUT
};
