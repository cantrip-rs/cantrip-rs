use cantrip_api::*;
use cantrip_mechanics::{partner_with, raid, tokens, triggers};
use cantrip_oracle as oracle;

/// "create a 1/1 white Human Soldier creature token" (CR 111.1, 111.4): one token made from the card's token definition, under the
/// controller of the ability (CR 111.2), as the ability resolves.
fn create_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Silvar, Devourer of the Free",
            "Partner with Silvar, Devourer of the Free (When this creature enters, target player may put Silvar into their hand from their library, then shuffle.)"
        ),
        // "At the beginning of your end step, if you attacked this turn, create a 1/1 white Human Soldier creature token." (CR 513.1,
        // CR 603.4): the "if you attacked this turn" clause is an intervening-if condition, the same raid check Searslicer Goblin uses.
        triggered(
            triggers::YOUR_END_STEP,
            create_human_soldier,
            "At the beginning of your end step, if you attacked this turn, create a 1/1 white Human Soldier creature token.",
        )
        .condition(raid::you_attacked_this_turn),
    ],
    ..oracle::TRYNN_CHAMPION_OF_FREEDOM
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
