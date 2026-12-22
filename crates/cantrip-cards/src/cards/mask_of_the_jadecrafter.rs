use cantrip_api::*;
use cantrip_mechanics::{tokens::{self, GOLEM}, unearth};
use cantrip_oracle as oracle;

/// "Create an X/X colorless Golem artifact creature token" (CR 111.4, 107.3): X is the value announced for the {X} when the
/// ability was activated (CR 602.2b), and the token is that size as it is made. The Mask is sacrificed as a cost, so it is already gone.
fn create_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let size = item.x as i32;
    tokens::create_sized(g, item.object, item.controller, &GOLEM, (size, size), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}, {T}").and(SACRIFICE_THIS), create_golem, "{X}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token. Activate only as a sorcery.")
            .sorcery_speed(),
        unearth::ability(mana("{2}{G}"), "Unearth {2}{G}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::MASK_OF_THE_JADECRAFTER
};

pub static EXTRA: &[&CardDef] = &[&GOLEM];
