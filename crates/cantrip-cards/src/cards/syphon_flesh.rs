use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices_choices, tokens};
use cantrip_oracle as oracle;

/// "Each other player sacrifices a creature of their choice. You create a 2/2 black Zombie creature token for each creature
/// sacrificed this way." (CR 701.21a, 101.4, 111.1): every player but you chooses in turn order, the creatures are sacrificed
/// at once, and one Zombie is made for each that was (a player with no creature, or who can't be made to sacrifice, adds none).
fn others_sacrifice_then_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = each_opponent_sacrifices_choices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::ZOMBIE, sacrificed.len() as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], others_sacrifice_then_zombies), ..oracle::SYPHON_FLESH };

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
