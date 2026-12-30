use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token. You gain 2 life." (CR 701.13a, 111.1):
/// the card can be in any graveyard. If the target is no longer legal the spell does nothing at all (CR 608.2b).
fn exile_target_creature_card_make_zombie_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile_all(&[card]);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    g.end_sentence();
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], exile_target_creature_card_make_zombie_and_gain_two),
    ..oracle::SHAMBLE_BACK
};
