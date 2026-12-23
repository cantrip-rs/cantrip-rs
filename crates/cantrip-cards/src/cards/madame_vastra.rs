use cantrip_api::*;
use cantrip_mechanics::{combat, partner_with, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dealt damage by Madame Vastra this turn dies, create a Clue token and a Food token" (CR 603.2): one
/// instruction that creates both at once, under the ability's controller (CR 111.2), so what replaces the creation of "one or
/// more tokens" applies to it once (CR 614.1a: Worldwalker Helm).
fn create_a_clue_and_a_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (clue, food) = (g.card_id(&tokens::CLUE), g.card_id(&tokens::FOOD));
    g.create_tokens_together(&[(clue, item.controller), (food, item.controller)])?;
    Ok(())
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

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::FOOD];
