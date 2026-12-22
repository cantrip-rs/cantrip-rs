use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, you gain 5 life."
/// (CR 207.2c, 603.4): an intervening "if" the shared revolt condition answers as the ability would trigger and again as it
/// resolves (Foot Mystic, Insectoid Exterminator and Lord Dregg print the same test).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::gain_life_amount::<5>,
        "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, you gain 5 life.",
    )
    .condition(history::disappear)],
    ..oracle::AIRDROP_AERONAUTS
};
