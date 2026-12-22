use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{3}{G}"),
            "Ninjutsu {3}{G} ({3}{G}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        // "Whenever this creature deals combat damage to a player, return target permanent card from your graveyard to your hand."
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::return_first_target_to_hand,
            "Whenever this creature deals combat damage to a player, return target permanent card from your graveyard to your hand.",
        )
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::SPRING_LEAF_AVENGER
};
