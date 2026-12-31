use cantrip_api::*;
use cantrip_mechanics::lands::{self, enters_tapped_choosing_a_color};
use cantrip_mechanics::tokens::{self, RAT};
use cantrip_oracle as oracle;

/// "{5}, {T}: Create a 1/1 black Rat creature token for each opponent you have." (CR 111.1, 701.7): the count is the
/// opponents at resolution, and all the tokens are made at once.
fn create_a_rat_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &RAT, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This land enters tapped. As it enters, choose a color" (CR 614.1c) and "{T}: Add one mana of the chosen color"
    // (CR 605.1a, 607.2d): the shared land template, as Crossroads Village prints it.
    enters: Some(enters_tapped_choosing_a_color),
    abilities: &[
        lands::TAP_FOR_THE_CHOSEN_COLOR,
        ability(cost("{5}, {T}"), create_a_rat_for_each_opponent, "{5}, {T}: Create a 1/1 black Rat creature token for each opponent you have."),
    ],
    ..oracle::BIG_APPLE_3_A_M
};

pub static EXTRA: &[&CardDef] = &[&RAT];
