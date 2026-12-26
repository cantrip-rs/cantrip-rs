use cantrip_api::*;
use cantrip_mechanics::{copy, embalm};
use cantrip_oracle as oracle;

/// "If this creature was embalmed": it is the token its embalm ability is creating (CR 702.128a), which is the ability whose instructions
/// are being carried out as it enters. A token that something else makes a copy of it wasn't.
fn embalmed(q: &dyn Query, entering: ObjectId) -> bool {
    q.obj(entering).token
        && q.instructing().is_some_and(|item| {
            item.kind == StackKind::Activated && q.activated_ability(item.ability).is_some_and(|ability| ability.text.starts_with("Embalm"))
        })
}

/// "You may have this creature enter as a copy of any creature on the battlefield, except if this creature was embalmed, the token has no mana
/// cost, it's white, and it's a Zombie in addition to its other types" (CR 614.1c, 707.2, 707.9b): a choice, not a target (CR 608.2d). The
/// exceptions are copiable values of the token (the ruling).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        if !embalmed(q, entering) {
            return copy;
        }
        let words = q.words(entering);
        copy.costless().colored(words.colors(ColorSet::of(Color::White))).with_subtype(words.subtype(Subtype::Zombie))
    })
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    abilities: &[embalm::ability(
        mana("{3}{U}{U}"),
        "Embalm {3}{U}{U} ({3}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Shapeshifter Cleric with no mana cost. Embalm only as a sorcery.)",
    )],
    ..oracle::VIZIER_OF_MANY_FACES
};
