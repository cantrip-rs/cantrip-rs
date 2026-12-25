use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "{T}: Create a 1/1 green Squirrel creature token." (CR 111.1, 608.2).
fn create_a_squirrel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SQUIRREL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Create a 1/1 green Squirrel creature token.\"",
    )],
    delayed: &[ability(TAP, create_a_squirrel, "{T}: Create a 1/1 green Squirrel creature token.")],
    enchant: Some(targets::LAND),
    ..oracle::SQUIRREL_NEST
};
