use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            effects::damage_each_creature_and_player::<3>,
            "When this creature dies, it deals 3 damage to each creature and each player.",
        ),
        ability(cost("{3}{R}{R}"), effects::return_this_to_hand, "{3}{R}{R}: Return this card from your graveyard to your hand.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::MAGMA_PHOENIX
};
