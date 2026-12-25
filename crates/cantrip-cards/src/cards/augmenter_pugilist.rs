use cantrip_api::*;
use cantrip_mechanics::{copy, lands, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "As long as you control eight or more lands, this creature": the creature itself, while its controller has that many.
fn itself_with_eight_or_more_lands(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && lands::count_you_control(q, source, &|c| c.is(CardType::Land)) >= 8
}

/// "Each other creature you control becomes a copy of it until end of turn, except those creatures aren't legendary" (CR 707.2,
/// 707.9b, 611.2c).
fn your_other_creatures_become_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    copy::each_other_becomes_a_copy(g, item, original, CardType::Creature, Some(item.controller), Copiable::nonlegendary);
    Ok(())
}

/// The sorcery side of the modal double-faced card (CR 712.8b).
pub static BACK: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], your_other_creatures_become_copies),
    ..oracle::ECHOING_EQUATION
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_eight_or_more_lands,
        plus_pt::<5, 5>,
        "As long as you control eight or more lands, this creature gets +5/+5.",
    )],
    back: Some(&BACK),
    ..oracle::AUGMENTER_PUGILIST
};
