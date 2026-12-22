use cantrip_api::*;
use cantrip_mechanics::{level_up, tokens};
use cantrip_oracle as oracle;

/// "Create two 3/3 green Elephant creature tokens" (CR 111.1): one instruction, so the two are made together and enter as
/// one event (CR 603.2c).
fn create_two_elephants(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEPHANT_3_3, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{1}{G}"), "Level up {1}{G}"),
        ability(TAP, tokens::create_a_3_3_elephant, "{T}: Create a 3/3 green Elephant creature token.")
            .condition(level_up::band_condition::<2, 5>),
        ability(TAP, create_two_elephants, "{T}: Create two 3/3 green Elephant creature tokens.")
            .condition(level_up::band_condition::<6, { i32::MAX }>),
    ],
    ..oracle::KAZANDU_TUSKCALLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEPHANT_3_3];
