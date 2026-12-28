use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player discards three cards" (CR 701.9, 101.4): every player chooses three cards of their hand, all of it if fewer, and the
/// cards are discarded together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_player_discards_cards::<3>),
    ..oracle::DELIRIUM_SKEINS
};
