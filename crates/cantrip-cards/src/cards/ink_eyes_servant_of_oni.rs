use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu, regenerate, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(
            mana("{3}{B}{B}"),
            "Ninjutsu {3}{B}{B} ({3}{B}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        // "You may put target creature card ...": the target is mandatory (CR 603.3d) and the "may" is asked as the ability resolves; the
        // card enters under the ability's controller, not its owner (CR 110.2a).
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::may_return_first_target_to_battlefield,
            "Whenever Ink-Eyes deals combat damage to a player, you may put target creature card from that player's graveyard onto the battlefield under your control.",
        )
        .targets(&[target(targets::creature_card_in_that_players_graveyard)]),
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate Ink-Eyes."),
    ],
    ..oracle::INK_EYES_SERVANT_OF_ONI
};
