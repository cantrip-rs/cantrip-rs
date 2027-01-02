use cantrip_api::*;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Whenever one or more Treefolk you control attack, add twice that much {G}." (CR 603.2c, 106.1): "that much" is how many
/// Treefolk attacked. It triggers on no mana ability, so it uses the stack (CR 605.1b).
fn add_twice_as_much_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers = g.event_objects(item).len() as u32;
    g.add_mana(item.controller, Mana::G, 2 * attackers);
    Ok(())
}

/// "You don't lose unspent green mana as steps and phases end." (CR 500.5): green read through this card's words (CR 612.2).
fn your_unspent_green_mana(q: &dyn Query, asker: &Asker, player: PlayerId, mana: Mana) -> bool {
    player == asker.controller && mana == q.words(asker.source).color(Color::Green).mana()
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Treefolk) }>,
        statics::have_vigilance,
        "Treefolk you control have vigilance.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Treefolk) }>),
        add_twice_as_much_green,
        "Whenever one or more Treefolk you control attack, add twice that much {G}.",
    )
    .once_per_batch()],
    mana_kept: &[your_unspent_green_mana],
    ..oracle::FANGORN_TREE_SHEPHERD
};
