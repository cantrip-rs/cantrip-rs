use cantrip_api::*;
use cantrip_mechanics::{replacements, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create three 1/1 red Devil creature tokens with ...": all three at once.
fn create_three_devils(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DEVIL, 3)?;
    Ok(())
}

pub static SPIKED_CORRIDOR: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_UNLOCK_THIS_LEFT_DOOR,
        create_three_devils,
        "When you unlock this door, create three 1/1 red Devil creature tokens with \"When this token dies, it deals 1 damage to any target.\"",
    )],
    ..oracle::SPIKED_CORRIDOR
};

/// "If a source you control would deal noncombat damage to an opponent" (CR 614.1a): the player alone, not a permanent they
/// control.
fn noncombat_damage_you_deal_to_an_opponent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if matches!(d.target, Target::Player(_)))
        && replacements::noncombat_damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
}

/// Torture Pit: "... it deals that much damage plus 2 instead."
pub static TORTURE_PIT: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        noncombat_damage_you_deal_to_an_opponent,
        replacements::plus::<2>,
        "If a source you control would deal noncombat damage to an opponent, it deals that much damage plus 2 instead.",
    )],
    ..oracle::TORTURE_PIT
};

pub static CARD: CardDef = CardDef { split: Some((&SPIKED_CORRIDOR, &TORTURE_PIT)), ..oracle::SPIKED_CORRIDOR_TORTURE_PIT };

pub static EXTRA: &[&CardDef] = &[&SPIKED_CORRIDOR, &TORTURE_PIT, &tokens::DEVIL];
