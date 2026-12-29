use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, statics, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice one of them. If you do, reveal cards from the top of your library until you reveal a creature card that
/// shares a creature type with the sacrificed creature. Put that card onto the battlefield and the rest on the bottom of your
/// library in a random order." (CR 701.21a, 118.12, 701.20a, 205.3m): one of the creatures that dealt the damage and is still
/// theirs to sacrifice; its types as it last existed (the rulings); none found, all go to the bottom.
fn sacrifice_one_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut dealers: Vec<ObjectId> = Vec::new();
    for &creature in g.event_objects(item) {
        if g.can_sacrifice(you, creature) && !dealers.contains(&creature) {
            dealers.push(creature);
        }
    }
    let chosen = choose::select(g, you, item.object, Purpose::Sacrifice, dealers, select::cards(select::up_to(1)))?;
    let Some(&creature) = chosen.first() else { return Ok(()) };
    g.sacrifice(you, &[creature]);
    g.end_sentence();
    let types = g.chars(creature).subtypes;
    let (found, rest) = library::reveal_until(g, you, &|q, card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) && statics::shares_creature_type(types, chars.subtypes)
    });
    if let Some(card) = found {
        g.put_onto_battlefield(card, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creatures_you_control_deal_combat_damage_to_a_player),
        sacrifice_one_of_them,
        "Whenever one or more creatures you control deal combat damage to a player, you may sacrifice one of them. If you do, reveal cards from the top of your library until you reveal a creature card that shares a creature type with the sacrificed creature. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::DESCENDANTS_FURY
};
