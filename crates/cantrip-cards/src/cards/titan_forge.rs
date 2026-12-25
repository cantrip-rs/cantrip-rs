use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The 9/9 colorless Golem artifact creature token. No shared 9/9 Golem exists, so it is card-local.
pub static GOLEM_9_9: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(9),
    toughness: Some(9),
    ..token!(Golem)
};

fn create_a_9_9_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GOLEM_9_9, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}, {T}"),
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "{3}, {T}: Put a charge counter on this artifact.",
        ),
        ability(
            cost("{T}").and(remove_counters(CounterKind::Charge, 3)),
            create_a_9_9_golem,
            "{T}, Remove three charge counters from this artifact: Create a 9/9 colorless Golem artifact creature token.",
        ),
    ],
    ..oracle::TITAN_FORGE
};

pub static EXTRA: &[&CardDef] = &[&GOLEM_9_9];
