use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may play two additional lands on each of your turns." (CR 305.2: the number of lands its controller can play
/// is increased, cumulative with other such effects, the ruling; CR 305.2a, 305.2b: lands already played this turn
/// count against it, whenever they were played.)
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::ExtraLandPlays(2)],
    ..oracle::AZUSA_LOST_BUT_SEEKING
};
