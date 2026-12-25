use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

const COPY_UNTIL_END_OF_TURN: Question = Question::new("Copy", "have it become a copy of a creature until end of turn?", "It has haste", "Copy a creature", "Enter as itself");

/// "As this artifact enters, you may have it become a copy of any creature on the battlefield until end of turn, except it has
/// haste" (CR 614.1c, 707.5, 611.2a): it enters as the copy, so the creature's own "as enters" and "when enters" abilities work.
/// `CopyAlso::until_end_of_turn` ends it.
fn enter_as_a_copy_until_end_of_turn(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| id != entry.object && g.chars(id).is(CardType::Creature)).collect();
    let also = CopyAlso { until_end_of_turn: true, ..CopyAlso::NONE };
    copy::enter_as_copy_and(g, entry, &creatures, |_, copied| copied.with_keyword(Keyword::Haste), also, &COPY_UNTIL_END_OF_TURN).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    enters_as_copy: Some(enter_as_a_copy_until_end_of_turn),
    ..oracle::CURSED_MIRROR
};
