use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::statics::shares_creature_type;
use cantrip_mechanics::triggers::{another_nontoken_you_control_enters, this_enters, CREATURE_TYPE};
use cantrip_oracle as oracle;

/// "Whenever Radagast or another nontoken creature you control enters" (CR 603.6a): Radagast himself, a token copy too (the
/// ruling), or another creature that is no token. The trigger is about the permanent that entered.
fn radagast_or_another_nontoken_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    this_enters(q, me.source, event)
        .and_then(|_| Fired::about(Target::Object(me.source)))
        .or_else(|| another_nontoken_you_control_enters::<CREATURE_TYPE>(q, me, event))
}

/// "Look at the top X cards of your library, where X is that creature's mana value. You may reveal a creature card that
/// doesn't share a creature type with a creature you control from among those cards and put it into your hand. Put the rest on
/// the bottom of your library in a random order." (CR 202.3, 205.3m, 608.2h, 701.20a): the mana value is the creature's now, or
/// as it last was; the creature types are those of the creatures you control as this resolves.
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let x = g.mana_value(creature) as usize;
    let mut yours = SubtypeSet::default();
    for id in g.permanents_of(item.controller) {
        let chars = g.chars(id);
        if chars.is(CardType::Creature) {
            yours = yours.union(chars.subtypes);
        }
    }
    look_at_top(
        g,
        item.controller,
        item.object,
        x,
        (0, 1),
        true,
        |card| card.is(CardType::Creature) && !shares_creature_type(card.subtypes, yours),
        Rest::BottomRandom,
    )?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, radagast_or_another_nontoken_creature_enters),
        look,
        "Whenever Radagast or another nontoken creature you control enters, look at the top X cards of your library, where X is that creature's mana value. You may reveal a creature card that doesn't share a creature type with a creature you control from among those cards and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::RADAGAST_THE_BROWN
};
