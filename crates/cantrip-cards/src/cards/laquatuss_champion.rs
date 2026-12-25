use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

/// "That player" is the target of the enters ability, resolved or still on the stack (the ruling, CR 607.1), whoever controls this
/// creature as it leaves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_player_loses_life::<6>, "When this creature enters, target player loses 6 life.")
            .targets(&[targets::PLAYER]),
        triggered(THIS_LEAVES, effects::that_targeted_player_gains_life::<6>, "When this creature leaves the battlefield, that player gains 6 life."),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature."),
    ],
    ..oracle::LAQUATUSS_CHAMPION
};
