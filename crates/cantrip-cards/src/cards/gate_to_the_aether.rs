use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PutOntoBattlefield", "put the revealed card onto the battlefield?", "Otherwise it stays on top", "Put it in", "Leave it");

/// "That player reveals the top card of their library. If it's an artifact, creature, enchantment, or land card, the player may
/// put it onto the battlefield." (CR 701.20a, 110.2a, 303.4f): under their control, an Aura with what it enchants chosen by
/// them; a card left where it is stays on top. The player is the one whose upkeep it is.
fn reveal_and_may_put(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let Some(&top) = top_of_library(g, player, 1).first() else { return Ok(()) };
    g.reveal(player, &[top]);
    let c = g.chars(top);
    if (c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Enchantment) || c.is(CardType::Land))
        && effects::ask_may_enter(g, player, item.object, &[(top, player)], Purpose::Ask(&ASK))?
    {
        g.put_onto_battlefield(top, player, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        reveal_and_may_put,
        "At the beginning of each player's upkeep, that player reveals the top card of their library. If it's an artifact, creature, enchantment, or land card, the player may put it onto the battlefield.",
    )],
    ..oracle::GATE_TO_THE_AETHER
};
