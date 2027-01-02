use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control an artifact with mana value 4 or greater" (CR 603.4, 202.3).
fn you_control_an_artifact_with_mana_value_four_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).is(CardType::Artifact) && q.mana_value(id) >= 4)
}

/// "Create a 4/4 green Rhino creature token with trample" (CR 111.1).
fn create_a_rhino(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RHINO, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_your_commander),
        create_a_rhino,
        "Whenever you attack with your commander, if you control an artifact with mana value 4 or greater, create a 4/4 green Rhino creature token with trample.",
    )
    .once_per_batch()
    .condition(you_control_an_artifact_with_mana_value_four_or_greater)],
    ..oracle::WKABI_SHIELD_OF_THE_NATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::RHINO];
