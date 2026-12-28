use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{3}"), "Cycling {3} ({3}, Discard this card: Draw a card.)"),
        // "You may put target creature card ...": the target is mandatory (CR 603.3d) and the "may" is asked as the ability resolves; the
        // card enters under the ability's controller, not its owner (CR 110.2a). The same trigger as Ink-Eyes, Servant of Oni.
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::may_return_first_target_to_battlefield,
            "Whenever this creature deals combat damage to a player, you may put target creature card from that player's graveyard onto the battlefield under your control.",
        )
        .targets(&[target(targets::creature_card_in_that_players_graveyard)]),
    ],
    ..oracle::SCION_OF_DARKNESS
};
