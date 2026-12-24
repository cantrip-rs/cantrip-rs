use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

/// "That player" is the target of the enters ability, resolved or still on the stack (Laquatus's Champion's ruling, CR 607.1),
/// whoever controls this creature as it leaves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_player_loses_life::<3>, "When this creature enters, target player loses 3 life.")
            .targets(&[targets::PLAYER]),
        triggered(THIS_LEAVES, effects::that_targeted_player_gains_life::<3>, "When this creature leaves the battlefield, that player gains 3 life."),
    ],
    ..oracle::SOUL_SCOURGE
};
