use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 black Rat creature token." (CR 111.1, 701.7a).
fn create_a_rat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RAT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Rat) }>,
        statics::have_menace,
        "Rats you control have menace.",
    )],
    abilities: &[
        ability(cost("{1}{B}, {T}"), create_a_rat, "{1}{B}, {T}: Create a 1/1 black Rat creature token."),
        ability(
            cost("{2}{B}{B}, {T}").and(sacrifice(3, offering::of_subtype::<{ lands::sub(Subtype::Rat) }>)),
            effects::gain_control_of_target,
            "{2}{B}{B}, {T}, Sacrifice three Rats: Gain control of target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::PIPER_OF_THE_SWARM
};

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
