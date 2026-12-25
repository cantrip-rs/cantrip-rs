use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// One rule for each opponent, about the creatures that player controls as blockers are declared (CR 509.1b, 611.2c), so each may
/// block with one creature.
fn each_opponent_blocks_with_at_most_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for player in opponents {
            g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfCombat);
        }
    });
    Ok(())
}

fn controlled_by_the_player_named(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    about == Target::Player(q.controller(id))
}

/// "As long as Mirri is tapped, no more than one creature can attack you each combat" (CR 508.1c): its controller alone, and no
/// planeswalker of theirs.
fn one_attacker_attacks_you_while_this_is_tapped(q: &dyn Query, asker: &Asker, target: Target) -> Option<u32> {
    (target == Target::Player(q.controller(asker.source)) && q.obj(asker.source).tapped).then_some(1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        each_opponent_blocks_with_at_most_one,
        "Whenever Mirri attacks, each opponent can't block with more than one creature this combat.",
    )],
    lasting_rules: &[LastingRule {
        text: "That player can't block with more than one creature this combat.",
        rule: LastingRuleKind::AtMostOneBlocks,
        applies: controlled_by_the_player_named,
    }],
    attack_limits: &[one_attacker_attacks_you_while_this_is_tapped],
    ..oracle::MIRRI_WEATHERLIGHT_DUELIST
};
