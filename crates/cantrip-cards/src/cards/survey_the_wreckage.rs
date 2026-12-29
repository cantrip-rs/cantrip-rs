use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target land. Create a 1/1 red Goblin creature token." (CR 701.8a, 701.7, 608.2c): the token is created whether or not the
/// land was destroyed; with its only target illegal the spell does nothing and no token is created (CR 608.2b, the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    tokens::create_goblins::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effect),
    ..oracle::SURVEY_THE_WRECKAGE
};
