use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens::{self, CITIZEN}};
use cantrip_oracle as oracle;

/// "Create a 1/1 green and white Citizen creature token." (CR 111.1)
fn create_a_citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CITIZEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_a_citizen, "I \u{2014} Create a 1/1 green and white Citizen creature token."),
        chapter(2, effects::plus_one_counters_on_target::<2>, "II \u{2014} Put two +1/+1 counters on target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(
            3,
            effects::target_creature_gets_and_gains_trample::<3, 3>,
            "III \u{2014} Target creature you control gets +3/+3 and gains trample until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::ORIGIN_OF_THE_HULK
};

pub static EXTRA: &[&CardDef] = &[&CITIZEN];
