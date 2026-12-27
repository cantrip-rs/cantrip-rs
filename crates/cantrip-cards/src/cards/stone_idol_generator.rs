use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::CREATURE_YOU_CONTROL_ATTACKS};
use cantrip_oracle as oracle;

/// "Create a 6/12 colorless Construct artifact creature token with trample" (CR 111.1). The {T} and the six energy counters are paid
/// as the ability is activated (CR 602.2b).
fn create_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CONSTRUCT_6_12_TRAMPLE, 1)?;
    Ok(())
}

/// "Whenever a creature you control attacks, you get {E} (an energy counter)." (CR 603.2, 107.14: one trigger per attacker) and
/// "{T}, Pay six {E}: Create a 6/12 colorless Construct artifact creature token with trample. Activate only as a sorcery." (CR 602.2,
/// 307.1 sorcery speed).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_YOU_CONTROL_ATTACKS,
            effects::you_get_energy::<1>,
            "Whenever a creature you control attacks, you get {E} (an energy counter).",
        ),
        ability(
            TAP.and(Cost::pay_energy(6)),
            create_construct,
            "{T}, Pay six {E}: Create a 6/12 colorless Construct artifact creature token with trample. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::STONE_IDOL_GENERATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CONSTRUCT_6_12_TRAMPLE];
