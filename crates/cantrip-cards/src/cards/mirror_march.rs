use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, triggers};
use cantrip_oracle as oracle;

/// The tokens copy the creature as it is or, once it has left, as it last was on the battlefield (CR 608.2h, 707.2), and enter
/// together (the 2019-01-25 rulings).
fn a_copy_for_each_flip_won(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let won = effects::flip_until_you_lose(g, item.controller);
    g.end_sentence();
    let copies: Vec<_> = (0..won).map(|_| (g.copiable_values(creature), item.controller)).collect();
    copy::create_token_copies_with_haste_exiled_at_end_step(g, item, &copies, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_you_control_enters::<{ CardType::Creature as u8 }>),
        a_copy_for_each_flip_won,
        "Whenever a nontoken creature you control enters, flip a coin until you lose a flip. For each flip you won, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end step.")],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::MIRROR_MARCH
};
