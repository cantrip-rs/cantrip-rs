use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::YOU_ATTACK};
use cantrip_oracle as oracle;

/// "Create a 3/3 colorless Phyrexian Golem artifact creature token" (CR 111.1). The token is made as the ability resolves; the
/// {T} and the three energy counters are paid as it is activated (CR 602.2b).
fn create_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOLEM, 1)?;
    Ok(())
}

/// "Whenever you attack, you get {E} (an energy counter)." (CR 603.2, 107.14) and "{T}, Pay {E}{E}{E}: Create a 3/3 colorless Phyrexian
/// Golem artifact creature token. Activate only as a sorcery." (CR 602.2, 307.1 sorcery speed).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOU_ATTACK, effects::you_get_energy::<1>, "Whenever you attack, you get {E} (an energy counter)."),
        ability(
            TAP.and(Cost::pay_energy(3)),
            create_a_golem,
            "{T}, Pay {E}{E}{E}: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::PHYREXIAN_IRONWORKS
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
