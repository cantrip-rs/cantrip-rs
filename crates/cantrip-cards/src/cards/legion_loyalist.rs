use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Can't be blocked by creature tokens" (CR 509.1b): asked of each possible block while the effect lasts. `on` is the creature the
/// restriction is on, and it is the attacker only in a block of that creature; a token may not be the blocker.
fn tokens_cant_block(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || !q.obj(blocker).token
}

/// The `LastingBlockRule` of `tokens_cant_block`: the card lists it first in `lasting_block_rules`.
const NO_TOKEN_BLOCKERS: LastingBlockRule = LastingBlockRule { text: "Can't be blocked by creature tokens", allows: tokens_cant_block };

/// "Creatures you control gain first strike and trample until end of turn and can't be blocked by creature tokens this turn" (CR
/// 611.2a, 611.2c): the creatures you control as the ability resolves; the gains and the block rule are one instruction, so the
/// state triggers judge them together.
fn first_strike_trample_and_no_token_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.controller(id) == you && g.chars(id).is(CardType::Creature)).collect();
    g.one_instruction(&mut |g| {
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike, Keyword::Trample]).0 }>(g, item)?;
        instruction(g, |g| {
            for &creature in &creatures {
                g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
            }
        });
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        first_strike_trample_and_no_token_blockers,
        "Whenever this creature and at least two other creatures attack, creatures you control gain first strike and trample until end of turn and can't be blocked by creature tokens this turn.",
    )],
    lasting_block_rules: &[NO_TOKEN_BLOCKERS],
    ..oracle::LEGION_LOYALIST
};
