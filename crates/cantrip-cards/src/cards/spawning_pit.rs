use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 2/2 colorless Spawn artifact creature token (CR 111.4). Card-local: the shared Spawn token is a 0/1 Eldrazi Spawn.
pub static SPAWN_2_2: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Spawn)
};

/// "Create a 2/2 colorless Spawn artifact creature token" (CR 111.1). The {1} and the two charge counters are paid as the ability is
/// activated (CR 602.2b).
fn create_a_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPAWN_2_2, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            sacrifice(1, targets::filters::creature),
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "Sacrifice a creature: Put a charge counter on this artifact.",
        ),
        ability(
            cost("{1}").and(remove_counters(CounterKind::Charge, 2)),
            create_a_spawn,
            "{1}, Remove two charge counters from this artifact: Create a 2/2 colorless Spawn artifact creature token.",
        ),
    ],
    ..oracle::SPAWNING_PIT
};

pub static EXTRA: &[&CardDef] = &[&SPAWN_2_2];
