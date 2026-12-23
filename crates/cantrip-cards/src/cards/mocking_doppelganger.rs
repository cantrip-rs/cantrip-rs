use cantrip_api::*;
use cantrip_mechanics::{copy, same_name};
use cantrip_oracle as oracle;

/// "Other creatures with the same name as this creature are goaded" (CR 701.15b, 201.2a): whoever controls them, by the names they and
/// this creature have now. The goader is this creature's controller; one with no name shares it with nothing.
fn others_with_its_name(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).is(CardType::Creature) && same_name(q, id, asker.source)
}

/// The rules text the copy's exception adds (CR 707.9a), part of its copiable values: a copy of this copy has it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Mocking Doppelganger (copy exception)",
    goads: &[others_with_its_name],
    text: "Other creatures with the same name as this creature are goaded.",
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of a creature an opponent controls, except it has [the exception's text]" (CR 614.1c,
/// 707.2): a choice, not a target. Declined, or with no such creature, it enters as itself, a 0/0.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let you = entry.controller;
    let candidates: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.state().opponents(you).any(|p| p == g.controller(id)))
        .collect();
    copy::enter_as_copy_of_one_of(g, entry, &candidates, |q, values| values.with_text(q.card_id(&EXCEPTION)), &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MOCKING_DOPPELGANGER };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
