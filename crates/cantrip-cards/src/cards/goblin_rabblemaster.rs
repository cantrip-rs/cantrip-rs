use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, other_creatures_of_subtype_you_control};
use cantrip_mechanics::{lands, pump, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, create a 1/1 red Goblin creature token with haste" (CR 111.1, 702.10).
fn goblin_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOBLIN_HASTE, 1)?;
    Ok(())
}

/// "It gets +1/+0 until end of turn for each other attacking Goblin" (CR 608.2h, 611.2c): the Goblins attacking as the
/// ability resolves, anyone's, the word read through this creature's text (CR 612.2); the bonus is locked in then.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let others = g.state().attackers.iter().filter(|a| a.id != item.object && g.chars(a.id).has_subtype(goblin)).count() as i32;
    pump(g, item.object, item.object, others, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>,
        attacks_each_combat_if_able,
        "Other Goblin creatures you control attack each combat if able.",
    )],
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            goblin_with_haste,
            "At the beginning of combat on your turn, create a 1/1 red Goblin creature token with haste.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            grow,
            "Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Goblin.",
        ),
    ],
    ..oracle::GOBLIN_RABBLEMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN_HASTE];
