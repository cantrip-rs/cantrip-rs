use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "A Doctor card" (CR 205.3m, 701.23b): the library may be searched and no card found.
const DOCTOR_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Doctor)]).called("Doctor");

/// "Search your library for a Doctor card, reveal it, put it into your hand, then shuffle." (CR 701.23).
fn find_a_doctor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, DOCTOR_CARD, true)?;
    Ok(())
}

pub static UNLIKELY_MEETING: CardDef = CardDef { spell: spell(&[], find_a_doctor), ..oracle::UNLIKELY_MEETING };

/// "Cast this spell only if you control two or more Doctors." (CR 601.3): a restriction on Twice Upon a Time itself, not on Unlikely
/// Meeting. The Doctors are not counted again as the spell resolves.
fn you_control_two_or_more_doctors(q: &dyn Query, asker: &Asker) -> bool {
    let doctor = q.words(asker.source).subtype(Subtype::Doctor);
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).has_subtype(doctor)).count() >= 2
}

/// "Take an extra turn after this one. Exile Twice Upon a Time." (CR 500.7, 608.2n): the spell exiles itself, so the card is not put into
/// the graveyard, and no Adventure sent it to exile, so it can't be cast from there.
fn take_an_extra_turn_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_extra_turns(item.controller, 1);
    g.exile_all(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], take_an_extra_turn_and_exile_this),
    cast_only_if: Some(you_control_two_or_more_doctors),
    adventure: Some(&UNLIKELY_MEETING),
    ..oracle::TWICE_UPON_A_TIME
};

pub static EXTRA: &[&CardDef] = &[&UNLIKELY_MEETING];
