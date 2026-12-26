use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        |g, item| effects::that_player_skips_their_next(g, item, SkippedPart::CombatPhase),
        "Whenever this creature deals combat damage to a player, that player skips their next combat phase.",
    )],
    ..oracle::BLINDING_ANGEL
};
