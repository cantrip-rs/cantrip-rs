use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{delayed, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you attack with one or more Goblins and/or Orcs" (CR 508.1m, 603.2c): a creature you declare as an attacker that is
/// a Goblin or an Orc, the words read through the source's text (CR 612.2); `.once_per_batch()` makes one of a declaration.
fn you_attack_with_a_goblin_or_orc(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Goblin) }>(q, me, event)
        .or_else(|| triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Orc) }>(q, me, event))
}

/// "Create a ... token named Ballistic Boulder that's tapped and attacking" (CR 508.4): its controller chooses what it attacks
/// (the ruling). "Sacrifice that token at end of combat" (CR 603.7c) is the card's delayed ability 0.
fn ballistic_boulder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let boulder = g.card_id(&tokens::BALLISTIC_BOULDER);
    let created = create_attacking_of_your_choice(g, item.controller, item.object, boulder, 1, true)?;
    delayed::at_end_of_combat_about(g, item, 0, &created);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_goblin_or_orc),
        ballistic_boulder,
        "Whenever you attack with one or more Goblins and/or Orcs, create a 2/1 colorless Construct artifact creature token with flying named Ballistic Boulder that's tapped and attacking. Sacrifice that token at end of combat.",
    )
    .once_per_batch()],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice that token at end of combat.")],
    ..oracle::MORDOR_TREBUCHET
};

pub static EXTRA: &[&CardDef] = &[&tokens::BALLISTIC_BOULDER];
