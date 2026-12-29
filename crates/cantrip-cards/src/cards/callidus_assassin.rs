use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Another target creature with the same name as this creature" (CR 115.1, 201.2): judged by the names both have now.
fn another_creature_with_the_same_name(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source
        && targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature)
        && cantrip_mechanics::same_name(q, id, asker.source))
}

/// The ability the copy's exception adds (CR 707.9a). Not a card anyone plays: a definition for the exception's ability to be
/// referred to by.
pub static EXCEPTION: CardDef = CardDef {
    name: "Callidus Assassin (copy exception)",
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy up to one other target creature with the same name as this creature.",
    )
    .targets(&[up_to_one(another_creature_with_the_same_name)])],
    ..CardDef::BLANK
};

const ENTER_TAPPED_AS_A_COPY: Question = Question::new(
    "CopyAsEnters",
    "enter tapped as a copy?",
    "It enters tapped, as a copy of the creature you choose next (the only creature, if there is one). If you don't, it enters as itself",
    "Choose a creature",
    "Enter as itself",
);

/// "You may have this creature enter tapped as a copy of any creature on the battlefield, except it has [the exception's
/// ability]" (CR 614.1c, 707.2, 707.9a): a choice, not a target (CR 608.2d). The ability is part of the copy's copiable values,
/// so a later copy of this creature has it too; declined, it enters as itself, untapped and without it (the rulings).
fn enter_tapped_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let creatures = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    let exception = |q: &dyn Query, values: Copiable| values.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 });
    if copy::enter_as_copy_and(g, entry, &creatures, exception, CopyAlso::NONE, &ENTER_TAPPED_AS_A_COPY)?.is_some() {
        entry.tapped = true;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_tapped_as_copy), ..oracle::CALLIDUS_ASSASSIN };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
