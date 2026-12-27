use cantrip_api::*;
use cantrip_mechanics::{flashback, lands, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. Put a +1/+1 counter on up to one target Zombie you control."
/// (CR 115.1, 400.7, 122.1). Each target is judged as it resolves: a creature card that is no longer legal is left out, and so
/// is a Zombie that has gone. Flashback {3}{B} (CR 702.34a).
fn crawl_from_the_cellar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        g.return_to_hand(&[card]);
    }
    let Some(zombie) = targets::object(g, item, 1) else { return Ok(()) };
    g.add_counters(zombie, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::CREATURE_CARD_IN_YOUR_GRAVEYARD,
            up_to_one(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>),
        ],
        crawl_from_the_cellar,
    ),
    ways: &[flashback::way(cost("{3}{B}"), "Flashback {3}{B}")],
    ..oracle::CRAWL_FROM_THE_CELLAR
};
