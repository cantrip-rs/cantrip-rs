use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The walk keywords come from the generated oracle (CR 702.14).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::may_cast_first_target_free_exiling_it, "Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.")
        .targets(&[target(targets::instant_or_sorcery_card_in_that_players_graveyard)])],
    ..oracle::WREXIAL_THE_RISEN_DEEP
};
