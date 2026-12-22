use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{2}{U}"),
            "Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        // "When this creature enters, return up to one target creature to its owner's hand."
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return up to one target creature to its owner's hand.")
            .targets(&[targets::CREATURE.between(0, 1)]),
    ],
    ..oracle::MOONSNARE_SPECIALIST
};
