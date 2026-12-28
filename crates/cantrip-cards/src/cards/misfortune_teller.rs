use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard. If it was a creature card, create a 2/2 black Rogue creature token. If it was a land
/// card, create a Treasure token. Otherwise, you gain 3 life." The card's types are read before it leaves (CR 400.7, 608.2h):
/// a creature card gets the Rogue, a land card the Treasure, a creature land card both, and any other card gains life. With the target
/// illegal on resolution nothing happens (CR 608.2b).
fn exile_and_branch_on_its_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.chars(card).is(CardType::Creature);
    let land = g.chars(card).is(CardType::Land);
    g.exile(card);
    g.end_sentence();
    if creature {
        tokens::create(g, item.controller, &tokens::ROGUE, 1)?;
    }
    if land {
        tokens::create_a_treasure(g, item)?;
    }
    if !creature && !land {
        effects::gain_life(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        exile_and_branch_on_its_type,
        "Whenever this creature enters or deals combat damage to a player, exile target card from a graveyard. If it was a creature card, create a 2/2 black Rogue creature token. If it was a land card, create a Treasure token. Otherwise, you gain 3 life.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::MISFORTUNE_TELLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROGUE, &tokens::TREASURE];
