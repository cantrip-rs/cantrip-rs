use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control is put into a graveyard" (CR 603.6c, 603.10a): from the battlefield, of any type, a token too, this
/// artifact itself among them, by who controlled it as it last was there and into whichever player's graveyard.
fn permanent_you_control_to_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.controller(*old) == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, permanent_you_control_to_graveyard),
            effects::you_get_energy::<1>,
            "Whenever a permanent you control is put into a graveyard, you get {E} (an energy counter).",
        ),
        ability(
            TAP.and(Cost::pay_energy(6)),
            library::look_at_top_cast_one_free_rest_to_bottom::<6>,
            "{T}, Pay six {E}: Look at the top six cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::AETHERWORKS_MARVEL
};
