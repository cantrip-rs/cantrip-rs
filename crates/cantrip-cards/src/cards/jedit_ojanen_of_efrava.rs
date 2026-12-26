use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with forestwalk." (CR 603.1, 111.4).
/// The token is made under the controller of the ability. It is not attacking or blocking.
fn create_a_cat_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CAT_WARRIOR_FORESTWALK, 1).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        create_a_cat_warrior,
        "Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with forestwalk.",
    )],
    ..oracle::JEDIT_OJANEN_OF_EFRAVA
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_WARRIOR_FORESTWALK];
