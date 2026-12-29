use cantrip_api::*;
use cantrip_mechanics::{behold, commander, effects, haste_until_end_of_turn, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 red Goblin creature tokens. Those tokens gain haste until end of turn." (CR 111.1, 611.2a, 702.10): the
/// tokens enter, then gain haste for the turn - a second sentence, so a second instruction.
fn two_hasty_goblins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::GOBLIN, 2)?;
    g.end_sentence();
    instruction(g, |g| {
        for &token in &made {
            haste_until_end_of_turn(g, item.object, token);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            two_hasty_goblins,
            "Lieutenant \u{2014} At the beginning of combat on your turn, if you control your commander, create two 1/1 red Goblin creature tokens. Those tokens gain haste until end of turn.",
        )
        // The lieutenant's intervening "if" (CR 603.4, 207.2c): asked as combat begins and again as the ability resolves.
        .condition(commander::you_control_your_commander),
        ability(
            cost("{2}").and(sacrifice(1, behold::goblin)),
            effects::damage_first_target::<1>,
            "{2}, Sacrifice a Goblin: This creature deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SIEGE_GANG_LIEUTENANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
