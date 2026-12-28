use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 blue Faerie creature token with flying. Draw a card." (CR 111.1, 121.1, 608.2c).
fn create_a_faerie_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_faerie(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}"),
        create_a_faerie_then_draw,
        "{3}{U}: Create a 1/1 blue Faerie creature token with flying. Draw a card.",
    )],
    ..oracle::FAERIE_FORMATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE];
