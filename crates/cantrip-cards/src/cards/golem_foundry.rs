use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

fn create_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOLEM, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            cantrip_mechanics::triggers::ARTIFACT_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Charge as usize }>,
            "Whenever you cast an artifact spell, you may put a charge counter on this artifact.",
        ),
        ability(
            remove_counters(CounterKind::Charge, 3),
            create_a_golem,
            "Remove three charge counters from this artifact: Create a 3/3 colorless Golem artifact creature token.",
        ),
    ],
    ..oracle::GOLEM_FOUNDRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOLEM];
