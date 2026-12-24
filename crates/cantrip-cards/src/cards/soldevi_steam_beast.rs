use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever this creature becomes tapped, target opponent gains 2 life." (CR 119.3, 608.2b): the opponent in slot 0 gains
        // the life if still a legal target as the ability resolves; the controller gains nothing.
        triggered(
            triggers::THIS_BECOMES_TAPPED,
            |g, item| effects::target_player_gains_life(g, item, 2),
            "Whenever this creature becomes tapped, target opponent gains 2 life.",
        )
        .targets(&[targets::OPPONENT]),
        ability(cost("{2}"), regenerate::this_effect, "{2}: Regenerate this creature."),
    ],
    ..oracle::SOLDEVI_STEAM_BEAST
};
