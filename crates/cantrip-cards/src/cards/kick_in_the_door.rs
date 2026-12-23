use cantrip_api::*;
use cantrip_mechanics::{combat, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. That creature gains haste until end of turn and can't be blocked by Walls this turn.
/// Venture into the dungeon." (CR 122.1, 702.10, 509.1b, 701.49): the block rule is this card's `lasting_block_rules`.
fn kick_in_the_door(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
    });
    g.end_sentence();
    effects::venture_into_the_dungeon(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], kick_in_the_door),
    lasting_block_rules: &[LastingBlockRule { text: "Can't be blocked by Walls", allows: combat::cant_be_blocked_by_subtype::<{ lands::sub(Subtype::Wall) }> }],
    ..oracle::KICK_IN_THE_DOOR
};
