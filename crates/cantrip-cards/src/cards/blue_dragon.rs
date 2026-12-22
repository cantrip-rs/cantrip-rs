use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Lightning Breath — When this creature enters, until your next turn, target creature an opponent controls gets -3/-0, up to one
/// other target creature gets -2/-0, and up to one other target creature gets -1/-0." Each -N/-0 is a continuous effect from the
/// Dragon that lasts until its controller's next turn begins (CR 611.2b, CR 514.2 does not end it). A target that is no longer legal
/// as the ability resolves is left alone and the others still get theirs (CR 608.2b).
fn lightning_breath(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // One sentence, one instruction: the three effects begin together, with one duration (CR 608.2c).
    instruction(g, |g| {
        for (index, power) in [(0, -3), (1, -2), (2, -1)] {
            if let Some(creature) = targets::object(g, item, index) {
                g.add_effect(item.object, creature, EffectKind::Pump(power, 0), Duration::UntilNextTurnOf(item.controller));
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        lightning_breath,
        "When this creature enters, until your next turn, target creature an opponent controls gets -3/-0, up to one other target creature gets -2/-0, and up to one other target creature gets -1/-0.",
    )
    .targets(&[
        targets::CREATURE_AN_OPPONENT_CONTROLS,
        targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, 1),
        targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, 1),
    ])],
    ..oracle::BLUE_DRAGON
};
