use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player discards a card." (CR 510.2, 603.2, 701.9a): the
/// player it damaged is the one who discards. Myriad (CR 702.116a) is the shared myriad helper.
pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::that_player_discards_a_card,
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::BANSHEE_OF_THE_DREAD_CHOIR
};
