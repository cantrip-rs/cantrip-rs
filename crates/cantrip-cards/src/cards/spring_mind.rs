use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.23a)
fn spring(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static SPRING: CardDef = CardDef { spell: spell(&[], spring), ..oracle::SPRING };

/// "Draw two cards." (CR 121.1)
fn mind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static MIND: CardDef = CardDef { spell: spell(&[], mind), ..oracle::MIND };

pub static CARD: CardDef = CardDef { split: Some((&SPRING, &MIND)), ..oracle::SPRING_MIND };
pub static EXTRA: &[&CardDef] = &[&SPRING, &MIND];
