use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Zombie enters" (CR 603.6a, 201.5): this permanent, whatever it is by then, or any
/// player's Zombie, a token or a noncreature one too; "Zombie" is a word of the Ghoul's text (CR 612.2).
fn this_or_a_zombie_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::of_subtype_enters::<{ lands::sub(Subtype::Zombie) }>(q, me, event))
}

/// "All non-Zombie creatures get -1/-1 until end of turn." (CR 611.2c): the creatures there as it resolves, and no other.
fn shrink_non_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    effects::pump_creatures_where(g, item.object, |q, id| !q.chars(id).has_subtype(zombie), -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_a_zombie_enters),
        shrink_non_zombies,
        "Whenever this creature or another Zombie enters, all non-Zombie creatures get -1/-1 until end of turn.",
    )],
    ..oracle::NOXIOUS_GHOUL
};
