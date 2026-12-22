use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::the_ring::the_ring_tempts_you;
use cantrip_mechanics::triggers::{self, Which, dying};
use cantrip_mechanics::{choose, select, tokens};
use cantrip_oracle as oracle;

/// "Amass Orcs 5, mill five cards, then return a creature card from your graveyard to the battlefield." (CR 701.47a, 701.17a, 608.2c):
/// the creature card does not target and need not be one of the milled ones (the ruling); one must be chosen if there is any.
fn amass_mill_and_return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    amass_orcs::<5>(g, item)?;
    g.mill(you, 5);
    let graveyard = g.state().zone(Zone::graveyard(you)).to_vec();
    let rule = select::creature_cards(select::as_many_as_can(1));
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?.first() {
        g.put_onto_battlefield(card, you, false)?;
    }
    Ok(())
}

/// "Whenever a commander an opponent controls dies" (CR 700.4, 603.10a, 903.3): any player's commander, controlled by an opponent as
/// it last was on the battlefield. It has died even if its owner then puts it into the command zone (CR 903.9a, the ruling).
fn commander_an_opponent_controls_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = dying(q, me.source, Which::A, event, |q, id| q.obj(id).commander)?;
    if q.state().opponents(me.controller).any(|p| p == q.controller(old)) { Fired::PLAIN } else { None }
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            amass_mill_and_return_a_creature,
            "When you cast this spell, amass Orcs 5, mill five cards, then return a creature card from your graveyard to the battlefield.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, commander_an_opponent_controls_dies),
            the_ring_tempts_you,
            "Whenever a commander an opponent controls dies, the Ring tempts you.",
        ),
    ],
    ..oracle::SAURON_LORD_OF_THE_RINGS
};
