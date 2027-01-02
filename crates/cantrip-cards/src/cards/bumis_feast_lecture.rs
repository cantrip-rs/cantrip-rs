use cantrip_api::*;
use cantrip_mechanics::{earthbend, permanents_with_subtype_you_control, tokens};
use cantrip_oracle as oracle;

/// "Create a Food token. Then earthbend X, where X is twice the number of Foods you control." (CR 111.10b, 701.66a, 608.2c,
/// 608.2h): the Foods are counted once the token is made, any Food artifact among them (the ruling).
fn food_then_earthbend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_food(g, item.controller)?;
    g.end_sentence();
    let x = 2 * permanents_with_subtype_you_control(g, item.controller, Subtype::Food) as i32;
    earthbend::earthbend(g, item, x)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[earthbend::TARGET], food_then_earthbend),
    delayed: &[earthbend::RETURN],
    ..oracle::BUMIS_FEAST_LECTURE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
