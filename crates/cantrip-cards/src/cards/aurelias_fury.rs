use cantrip_api::*;
use cantrip_mechanics::{damage_divided, history, lasting_rules, targets};
use cantrip_oracle as oracle;

/// The total to divide as the spell is cast (CR 601.2d): X.
fn x_divided(_: &dyn Query, _: &Asker, x: u32) -> u32 {
    x
}

/// "Aurelia's Fury deals X damage divided as you choose among any number of targets. Tap each creature dealt damage this way.
/// Players dealt damage this way can't cast noncreature spells this turn." (CR 120.3, 601.2d, 608.2b, 608.2c): only what was
/// actually dealt damage is tapped or restricted, not what had it prevented or was an illegal target. The creatures are
/// tapped together.
fn aurelias_fury(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_divided(g, item);
    let creatures: Vec<ObjectId> = history::permanents_dealt_damage_by(g.history(), item.object, before)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    let players = history::players_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    g.tap_together(&creatures);
    g.end_sentence();
    instruction(g, |g| {
        for player in players {
            g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], aurelias_fury),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: Some(x_divided) }),
    lasting_rules: &[LastingRule {
        text: "Players dealt damage this way can't cast noncreature spells this turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::noncreature_spells,
    }],
    ..oracle::AURELIAS_FURY
};
