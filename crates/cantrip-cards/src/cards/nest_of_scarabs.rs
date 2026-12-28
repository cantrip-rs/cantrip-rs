use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Insect creature token (CR 111.4). Nest of Scarabs makes it.
pub static INSECT_BLACK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    ..tokens::INSECT
};

/// "Create that many 1/1 black Insect creature tokens." (CR 111.1)
fn create_that_many_insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &INSECT_BLACK, item.data[0])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_PUT_MINUS_ONE_COUNTERS_ON_A_CREATURE,
        create_that_many_insects,
        "Whenever you put one or more -1/-1 counters on a creature, create that many 1/1 black Insect creature tokens.",
    )],
    ..oracle::NEST_OF_SCARABS
};

pub static EXTRA: &[&CardDef] = &[&INSECT_BLACK];
