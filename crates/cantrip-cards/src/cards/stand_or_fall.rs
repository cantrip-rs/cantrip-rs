use cantrip_api::*;
use cantrip_mechanics::{choose, players, triggers};
use cantrip_oracle as oracle;

/// The card's lasting rule. About no object it is the rule itself; about a creature it marks that creature as one of a
/// chosen pile and adds nothing to what the rule forbids. Its value is the number of the resolution it belongs to.
const ONLY_THE_CHOSEN_BLOCK: u8 = 0;

/// The numbers of the resolutions of `source`'s ability whose rule still lasts.
fn resolutions(q: &dyn Query, source: ObjectId) -> impl Iterator<Item = u32> + '_ {
    q.state().effects.iter().filter(move |e| e.source == source).filter_map(|e| match e.kind {
        EffectKind::LastingRule { about: Target::None, value, .. } => Some(value),
        _ => None,
    })
}

/// "Only creatures in the chosen piles can block" (CR 509.1b, 611.2c): every creature that the resolution this rule belongs to
/// (`Query::replacement_value`) put in no chosen pile, one that enters or becomes a creature later included.
fn in_no_chosen_pile(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    let resolution = q.replacement_value();
    !q.state().effects.iter().any(|e| {
        e.source == asker.source
            && matches!(e.kind, EffectKind::LastingRule { about, value, .. } if about == Target::Object(id) && value == resolution)
    })
}

/// "For each defending player, separate all creatures that player controls into two piles and that player chooses one. Only creatures
/// in the chosen piles can block this turn." (CR 700.3, 608.2c-d, 611.2c): every opponent is a defending player (CR 506.2,
/// 802.2a). In turn order (CR 101.4) you separate each one's creatures and that player chooses a pile, either possibly empty; then the rule
/// begins, for the rest of the turn whatever becomes of this enchantment (CR 611.2a). Each resolution's rule holds on its own, so
/// a creature must be in a chosen pile of each to block.
fn separate_each_defenders_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let defenders: Vec<PlayerId> = g.state().apnap().filter(|&p| p != you).collect();
    let mut standing: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &defenders, |g, defender| {
        standing.extend(choose::you_separate_the_creatures_of(g, item, defender)?.0);
        Ok(())
    })?;
    let resolution = resolutions(g, item.object).max().map_or(0, |last| last + 1);
    instruction(g, |g| {
        g.add_lasting_rule_with_value(item, ONLY_THE_CHOSEN_BLOCK, Target::None, resolution, Duration::EndOfTurn);
        for &creature in &standing {
            g.add_lasting_rule_with_value(item, ONLY_THE_CHOSEN_BLOCK, Target::Object(creature), resolution, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        separate_each_defenders_creatures,
        "At the beginning of combat on your turn, for each defending player, separate all creatures that player controls into two piles and that player chooses one. Only creatures in the chosen piles can block this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Only creatures in the chosen piles can block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: in_no_chosen_pile,
    }],
    ..oracle::STAND_OR_FALL
};
