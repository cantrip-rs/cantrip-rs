use cantrip_api::*;
use cantrip_mechanics::{lands, library, statics, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have "Whenever this creature deals combat damage to a player, exile the top card of your library.
/// You may play that card this turn."" (CR 613.1f, 510.2, 603.2). "Your library" is the granted ability's controller's, the
/// Sliver's controller (CR 113.8).
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        library::exile_top_card_play_this_turn,
        "Whenever this creature deals combat damage to a player, exile the top card of your library. You may play that card this turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"Whenever this creature deals combat damage to a player, exile the top card of your library. You may play that card this turn.\"",
    )],
    ..oracle::CAPRICIOUS_SLIVER
};
