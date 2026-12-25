use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Bird creature token with flying for each age counter on it" (CR 111.1, 608.2h): its age counters as it last
/// existed on the battlefield.
fn create_a_bird_for_each_age_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let age = g.obj(item.object).counters(CounterKind::Age).max(0) as u32;
    tokens::create(g, item.controller, &tokens::BIRD, age)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{W/U}")),
            "Cumulative upkeep {W} or {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::THIS_DIES, create_a_bird_for_each_age_counter, "When this creature dies, create a 1/1 white Bird creature token with flying for each age counter on it."),
    ],
    ..oracle::J_TUN_OWL_KEEPER
};
pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
