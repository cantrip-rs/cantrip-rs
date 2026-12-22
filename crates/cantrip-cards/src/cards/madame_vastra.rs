use cantrip_api::*;
use cantrip_mechanics::{combat, partner_with, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dealt damage by Madame Vastra this turn dies, create a Clue token and a Food token" (CR 603.2): both
/// tokens go to the ability's controller (CR 111.2). `tokens::investigate` is what creates a Clue token (CR 701.16a).
fn create_a_clue_and_a_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)?;
    tokens::create_food(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Jenny Flint",
            "Partner with Jenny Flint (When this creature enters, target player may put Jenny Flint into their hand from their library, then shuffle.)"
        ),
        triggered(
            triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
            create_a_clue_and_a_food,
            "Whenever a creature dealt damage by Madame Vastra this turn dies, create a Clue token and a Food token.",
        ),
    ],
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    ..oracle::MADAME_VASTRA
};
