use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, pump, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player creates X 2/2 black Zombie creature tokens, then up to one target creature gets -1/-1 until end of turn for each
/// Zombie that player controls." (CR 107.3a, 608.2b, 611.2a): the tokens first, then the Zombies the player controls, the new
/// ones included, counted once as the effect begins. A player who is an illegal target gets no tokens, and nothing is known of the
/// Zombies of an illegal target (CR 608.2b), so the creature then gets nothing.
fn salvation(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = targets::player(g, item, 0);
    if let Some(player) = player {
        tokens::create(g, player, &tokens::ZOMBIE, item.x)?;
        g.end_sentence();
    }
    let (Some(creature), Some(player)) = (targets::object(g, item, 1), player) else { return Ok(()) };
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let n = permanents_with_subtype_you_control(g, player, zombie) as i32;
    instruction(g, |g| pump(g, item.object, creature, -n, -n));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, up_to_one(targets::CREATURE.filter)], salvation),
    ..oracle::DARK_SALVATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
