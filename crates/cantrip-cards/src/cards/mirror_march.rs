use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// The tokens copy the creature as it is or, once it has left, as it last was on the battlefield (CR 608.2h, 707.2), and enter
/// together (the 2019-01-25 rulings).
fn a_copy_for_each_flip_won(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let won = effects::flip_until_you_lose(g, item.controller);
    g.end_sentence();
    let copies: Vec<_> = (0..won).map(|_| (g.copiable_values(creature), item.controller)).collect();
    let tokens = g.create_token_copies_together(&copies)?;
    g.end_sentence();
    instruction(g, |g| {
        for &token in &tokens {
            effects::gain_haste(g, item.object, token);
        }
    });
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

/// Only those tokens, while they are still on the battlefield (CR 603.7c, 400.7).
fn exile_those_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let there: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&id| targets::permanent(g, id)).collect();
    g.exile_all(&there);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_you_control_enters::<{ CardType::Creature as u8 }>),
        a_copy_for_each_flip_won,
        "Whenever a nontoken creature you control enters, flip a coin until you lose a flip. For each flip you won, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end step.")],
    delayed: &[delayed_trigger(exile_those_tokens, "Exile them at the beginning of the next end step.")],
    ..oracle::MIRROR_MARCH
};
