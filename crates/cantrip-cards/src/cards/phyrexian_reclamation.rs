use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Paying life is a cost a player may pay only with at least that much life (CR 119.4);
        // with its target gone by resolution the ability doesn't resolve, the cost staying paid (CR 608.2b).
        ability(
                cost("{1}{B}").and(life(2)),
                effects::return_first_target_to_hand,
                "{1}{B}, Pay 2 life: Return target creature card from your graveyard to your hand.",
            )
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::PHYREXIAN_RECLAMATION
};
