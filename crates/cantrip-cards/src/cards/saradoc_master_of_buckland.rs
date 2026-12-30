use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever Saradoc or another nontoken creature you control with power 2 or less enters" (CR 603.6a): Saradoc at any power
/// (the 2023-06-16 ruling), another creature judged as it is on the battlefield, counters and static effects included.
fn saradoc_or_a_small_nontoken_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    if !to.is(ZoneKind::Battlefield) {
        return None;
    }
    if *new == me.source {
        return Fired::PLAIN;
    }
    let chars = q.chars(*new);
    if q.controller(*new) == me.controller && !q.obj(*new).token && chars.is(CardType::Creature) && chars.power.is_some_and(|p| p <= 2) {
        Fired::PLAIN
    } else {
        None
    }
}

/// "Create a 1/1 white Halfling creature token" (CR 111.1).
fn create_a_halfling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HALFLING, 1)?;
    Ok(())
}

/// "Other ... Halflings" for the tap cost: the word is read through Saradoc's own text (CR 612.2).
fn another_halfling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Halfling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, saradoc_or_a_small_nontoken_creature_enters),
            create_a_halfling,
            "Whenever Saradoc or another nontoken creature you control with power 2 or less enters, create a 1/1 white Halfling creature token.",
        ),
        ability(
            // No {T} symbol, so a creature that came this turn can be tapped (CR 302.6).
            tap_untapped(2, another_halfling),
            effects::this_gets_and_gains_lifelink::<2, 0>,
            "Tap two other untapped Halflings you control: Saradoc gets +2/+0 and gains lifelink until end of turn.",
        ),
    ],
    ..oracle::SARADOC_MASTER_OF_BUCKLAND
};

pub static EXTRA: &[&CardDef] = &[&tokens::HALFLING];
