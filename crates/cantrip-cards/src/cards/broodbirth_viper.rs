use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may draw a card." (CR 510.2, 603.2, 121.1): the controller
/// decides whether to draw. Myriad (CR 702.116a) is the shared myriad helper.
pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::may_draw_a_card,
            "Whenever this creature deals combat damage to a player, you may draw a card.",
        ),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::BROODBIRTH_VIPER
};
