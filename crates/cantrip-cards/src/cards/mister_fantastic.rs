use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Copy target triggered ability you control twice. You may choose new targets for the copies." (CR 707.10, 707.10c): two copies, each
/// with its own choice of targets, neither triggered. With the ability no longer there this does nothing (CR 608.2b).
fn copy_target_ability_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..2 {
        g.copy_ability(item.target(0), item.controller, true)?;
    }
    Ok(())
}

/// Reach and vigilance are core keywords read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            |g, item| effects::draw(g, item, 1),
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, draw a card.",
        )
        .condition(history::you_cast_a_noncreature_spell_this_turn),
        ability(
            cost("{R}{G}{W}{U}").and(TAP),
            copy_target_ability_twice,
            "{R}{G}{W}{U}, {T}: Copy target triggered ability you control twice. You may choose new targets for the copies.",
        )
        .targets(&[targets::YOUR_TRIGGERED_ABILITY]),
    ],
    ..oracle::MISTER_FANTASTIC
};
