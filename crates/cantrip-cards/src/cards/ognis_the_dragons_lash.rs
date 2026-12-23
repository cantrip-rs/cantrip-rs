use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever a creature you control with haste attacks" (CR 508.1m, 702.10): each creature you control that attacks while it has
/// haste - Ognis itself included, it has haste - is one event, so each attacker makes its own Treasure.
fn creature_you_control_with_haste_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.chars(*attacker).has(Keyword::Haste) => Fired::PLAIN,
        _ => None,
    }
}

/// "... create a tapped Treasure token" (CR 111.1, 111.10a): one predefined Treasure, entering tapped, under the controller.
fn create_a_tapped_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_treasure(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_you_control_with_haste_attacks),
        create_a_tapped_treasure,
        "Whenever a creature you control with haste attacks, create a tapped Treasure token.",
    )],
    ..oracle::OGNIS_THE_DRAGONS_LASH
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
