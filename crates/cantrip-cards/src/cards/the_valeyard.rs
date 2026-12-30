use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If an opponent would face a villainous choice, they face that choice an additional time" (CR 701.55c), whoever's spell or
/// ability says it, and "While voting, you may vote an additional time" (CR 701.38d): both are rules of the game while The Valeyard
/// is on the battlefield.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::OpponentsAdditionalVillainousChoices(1), PlayRule::AdditionalVotes(1)],
    ..oracle::THE_VALEYARD
};
