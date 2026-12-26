use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_BECOMES_MONSTROUS;
use cantrip_mechanics::{monstrosity, targets};
use cantrip_oracle as oracle;

/// "Tap up to four target creatures. Those creatures don't untap during their controllers' untap steps for as long as you control
/// this creature." (CR 701.26a, 502.3, 611.2b): the creatures chosen that are still legal as the ability resolves (CR 608.2b) are
/// tapped together, and each gets a `DoesntUntap` effect held `WhileSourceControlled` from this creature, so it ends the first time
/// this creature is gone or another player controls it, as Dungeon Geists' does. With none chosen it does nothing.
fn tap_each_and_hold_while_you_control_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    if creatures.is_empty() {
        return Ok(());
    }
    g.tap_together(&creatures);
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::WhileSourceControlled);
        }
    });
    Ok(())
}

const MONSTROSITY: &str = "{6}{U}{U}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{6}{U}{U}"), monstrosity::monstrosity_of_this::<4>, MONSTROSITY),
        triggered(
            THIS_BECOMES_MONSTROUS,
            tap_each_and_hold_while_you_control_source,
            "When this creature becomes monstrous, tap up to four target creatures. Those creatures don't untap during their controllers' untap steps for as long as you control this creature.",
        )
        .targets(&[up_to(4, targets::CREATURE.filter)]),
    ],
    ..oracle::SHIPBREAKER_KRAKEN
};
