use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may play an additional land on each of your turns." (CR 305.2: cumulative with other such effects.)
/// "Play with the top card of your library revealed." (CR 401.5, 701.20a.)
/// "You may play lands from the top of your library." (CR 305.1, 604.1: ordinary timing and land limits apply.)
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::ExtraLandPlays(1), PlayRule::RevealLibraryTop, PlayRule::LibraryTopLands],
    ..oracle::ORACLE_OF_MUL_DAYA
};
