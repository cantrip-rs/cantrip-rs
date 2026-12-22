use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            SACRIFICE_THIS,
            effects::damage_each_creature_without_flying::<2>,
            "Sacrifice this creature: It deals 2 damage to each creature without flying.",
        ),
        ability(cost("{R}{R}{R}"), effects::return_this_to_hand, "{R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your upkeep.")
            .from(ZoneKind::Graveyard)
            .condition(cantrip_mechanics::your_upkeep),
    ],
    ..oracle::SHARD_PHOENIX
};
