use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create three 1/1 red Goblin creature tokens." and "{1}{R}, Sacrifice a Goblin: This creature
/// deals 2 damage to any target." Any Goblin you control may be sacrificed, this creature included (CR 701.21a); the damage
/// is then dealt by it as it last existed (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_goblins::<3>, "When this creature enters, create three 1/1 red Goblin creature tokens."),
        ability(
            cost("{1}{R}").and(sacrifice(1, behold::goblin)),
            effects::damage_first_target::<2>,
            "{1}{R}, Sacrifice a Goblin: This creature deals 2 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SIEGE_GANG_COMMANDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
