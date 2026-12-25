use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Until your next upkeep, this creature can't phase out." (CR 611.2a, 101.2): neither in the untap step before that upkeep nor by
/// an effect.
fn cant_phase_out_until_your_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let until = Duration::UntilNextStepOf { step: Step::Upkeep, player: Some(item.controller) };
    g.add_effect(item.object, item.object, EffectKind::CantPhaseOut, until);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_PHASES_OUT_OR_LEAVES_THE_BATTLEFIELD,
            effects::you_mill::<3>,
            "When this creature phases out or leaves the battlefield, mill three cards.",
        ),
        ability(cost("{U}"), cant_phase_out_until_your_next_upkeep, "{U}: Until your next upkeep, this creature can't phase out."),
    ],
    ..oracle::ERTAIS_FAMILIAR
};
