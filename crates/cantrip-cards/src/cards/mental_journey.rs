use cantrip_api::*;
use cantrip_mechanics::{effects, typecycling};
use cantrip_oracle as oracle;

/// "Draw three cards." (CR 121.1)
fn draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three),
    abilities: &[typecycling::basic_landcycling(mana("{1}{U}"), "Basic landcycling {1}{U}")],
    ..oracle::MENTAL_JOURNEY
};
