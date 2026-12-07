use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::library;
use cantrip_mechanics::triggers::{annihilator, CAST_THIS_SPELL, PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE};
use cantrip_oracle as oracle;

/// "When you cast this spell, draw four cards" (CR 121.1).
fn draw_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 4)
}

/// "Its owner shuffles their graveyard into their library."
fn shuffle_graveyard_in(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    library::shuffle_graveyard_into_library(g, owner);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CAST_THIS_SPELL, draw_four, "When you cast this spell, draw four cards."),
        annihilator::<4>("Annihilator 4 (Whenever this creature attacks, defending player sacrifices four permanents of their choice.)"),
        triggered(PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE, shuffle_graveyard_in, "When Kozilek is put into a graveyard from anywhere, its owner shuffles their graveyard into their library."),
    ],
    ..oracle::KOZILEK_BUTCHER_OF_TRUTH
};
