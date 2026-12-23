use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control a creature with the greatest power among creatures on the battlefield" (CR 208.1, 603.4): true when the greatest
/// power of any creature on the battlefield is the power of a creature you control, a tie included (a creature with no number as its
/// power is not counted). It is an intervening "if", so it is read on the trigger and again on resolution.
fn you_control_a_creature_with_the_greatest_power(q: &dyn Query, me: &Asker) -> bool {
    let powers = q
        .state()
        .battlefield()
        .iter()
        .map(|&id| (q.controller(id), q.chars(id)))
        .filter(|(_, c)| c.is(CardType::Creature))
        .filter_map(|(p, c)| c.power.map(|power| (p, power)));
    let greatest = powers.clone().map(|(_, power)| power).max();
    greatest.is_some_and(|greatest| powers.clone().any(|(p, power)| p == me.controller && power == greatest))
}

/// "... create a 1/1 white Human Soldier creature token" (CR 111.1): one predefined token under your control.
fn create_a_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        create_a_human_soldier,
        "Whenever Éomer attacks, if you control a creature with the greatest power among creatures on the battlefield, create a 1/1 white Human Soldier creature token.",
    )
    .condition(you_control_a_creature_with_the_greatest_power)],
    ..oracle::OMER_OF_THE_RIDDERMARK
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
