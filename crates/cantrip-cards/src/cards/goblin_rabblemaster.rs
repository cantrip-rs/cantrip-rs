use cantrip_api::*;
use cantrip_mechanics::{pump, tokens, triggers};
use cantrip_oracle as oracle;

/// "Other Goblin creatures you control attack each combat if able" (CR 508.1d): a rule of this creature's about those Goblins and no
/// ability they have (CR 613.11), so one that has lost all its abilities must attack too. The word is read through this creature's text
/// (CR 612.2).
fn your_other_goblins_attack_if_able(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    creature != asker.source && q.controller(creature) == asker.controller && q.chars(creature).has_subtype(q.words(asker.source).subtype(Subtype::Goblin))
}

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
    attack_requirements: &[your_other_goblins_attack_if_able],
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
