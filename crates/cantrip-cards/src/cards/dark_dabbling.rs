use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, spell_mastery, targets};
use cantrip_oracle as oracle;

/// "Regenerate target creature. Draw a card. ... Spell mastery — If there are two or more instant and/or sorcery cards in your
/// graveyard, also regenerate each other creature you control." (CR 701.19a, 207.2c): the graveyard is counted after the draw (CR
/// 608.2c), while this spell is still on the stack (CR 608.2n), so it does not count itself. "Other" is than the target, which may
/// be anyone's.
fn regenerate_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target(g, item, 0);
    g.end_sentence();
    effects::draw(g, item, 1)?;
    g.end_sentence();
    if spell_mastery(g, item.controller) {
        let target = targets::object(g, item, 0);
        instruction(g, |g| {
            for creature in g.permanents_of(item.controller) {
                if g.chars(creature).is(CardType::Creature) && target != Some(creature) {
                    regenerate::permanent(g, item.object, creature);
                }
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], regenerate_and_draw),
    ..oracle::DARK_DABBLING
};
