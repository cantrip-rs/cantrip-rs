use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If you would flip a coin" (CR 614.1a, 705.1): each coin this artifact's controller would flip, one of several flipped at once
/// too.
fn a_coin_you_would_flip(_: &dyn Query, me: &Asker, flipper: PlayerId) -> bool {
    flipper == me.controller
}

pub static CARD: CardDef = CardDef { coin_doublers: &[a_coin_you_would_flip], ..oracle::KRARKS_THUMB };
