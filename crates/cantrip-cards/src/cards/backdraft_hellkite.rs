use cantrip_api::*;
use cantrip_mechanics::{grant_flashback_to_each_instant_and_sorcery_card, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        grant_flashback_to_each_instant_and_sorcery_card,
        "Whenever this creature attacks, each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.",
    )],
    ..oracle::BACKDRAFT_HELLKITE
};
