use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const AGAIN: Question = Question::new(
    "CrookedScales", "pay {cost} and flip again?", "Your targeted creature is destroyed unless you pay and repeat the process", "Pay {cost}", "Don't pay",
);

/// "Unless you pay {3} and repeat this process" (CR 118.12a, 608.2c): the same two creatures, for as long as the flips are lost and
/// paid for. A target no longer legal is not destroyed (CR 608.2b), and the process may still be repeated for the other.
fn flip_until_one_is_destroyed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let slot = loop {
        if g.flip_coin(you) {
            break 0;
        }
        g.end_sentence();
        if !g.may_pay(g.item_asker(item, you), item.object, cost("{3}"), &AGAIN)? {
            break 1;
        }
        g.end_sentence();
    };
    g.end_sentence();
    let Some(creature) = targets::object(g, item, slot) else { return Ok(()) };
    g.destroy(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}").and(TAP), flip_until_one_is_destroyed,
        "{4}, {T}: Flip a coin. If you win the flip, destroy target creature an opponent controls. If you lose the flip, destroy target creature you control unless you pay {3} and repeat this process.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS, targets::CREATURE_YOU_CONTROL])],
    ..oracle::CROOKED_SCALES
};
