use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Make Mischief deals 1 damage to any target. Create a 1/1 red Devil creature token. It has 'When this token dies, it deals 1
/// damage to any target.'" (CR 120.3, 111.1, 608.2c): two sentences, the damage first. With its one target illegal the spell
/// doesn't resolve, so no token is made (CR 608.2b).
fn damage_then_a_devil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::DEVIL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], damage_then_a_devil), ..oracle::MAKE_MISCHIEF };

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL];
